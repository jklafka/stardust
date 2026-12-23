import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import test from "node:test";
import { onRequestGet } from "../functions/api/health.js";
import { onRequest as auth } from "../functions/api/auth/[action].js";

function migrate(db) {
  for (const file of readdirSync("migrations").filter(f => f.endsWith(".sql")).sort()) {
    db.exec(readFileSync("migrations/" + file, "utf8"));
  }
}

test("health requires a bound, migrated database", async (t) => {
  const db = new DatabaseSync(":memory:");
  t.after(() => db.close());
  for (const env of [{}, { DB: db }]) {
    const response = await onRequestGet({ env });
    assert.equal(response.status, 503);
    assert.deepEqual(await response.json(), { ok: false });
  }
  migrate(db);
  const response = await onRequestGet({ env: { DB: db } });
  assert.equal(response.status, 200);
  assert.equal(response.headers.get("Cache-Control"), "no-store");
  assert.deepEqual(await response.json(), { ok: true });
});

test("account records are unique, scoped and deleted together", (t) => {
  const db = new DatabaseSync(":memory:");
  t.after(() => db.close());
  migrate(db);
  db.exec(`
    INSERT INTO users(id) VALUES ('a'), ('b');
    INSERT INTO identities VALUES ('google','123','a');
    INSERT INTO sessions VALUES ('hash','a',123456);
    INSERT INTO saved_games(user_id,snapshot) VALUES ('a','{"v":3}');
    INSERT INTO best_scores VALUES ('a','small',32), ('a','large',64), ('b','small',8);
  `);
  for (const sql of [
    "INSERT INTO identities VALUES ('google','123','b')",
    "INSERT INTO best_scores VALUES ('a','small',99)",
    "INSERT INTO saved_games(user_id,snapshot) VALUES ('a','{}')",
  ]) assert.throws(() => db.exec(sql), /UNIQUE/);
  db.exec("DELETE FROM users WHERE id='a'");
  for (const table of ["identities", "sessions", "saved_games", "best_scores"]) {
    assert.equal(db.prepare(`SELECT * FROM ${table} WHERE user_id='a'`).get(), undefined);
  }
  assert.equal(db.prepare("SELECT score FROM best_scores WHERE user_id='b'").get().score, 8);
});

// Keep D1's async statement interface while running SQL against real SQLite.
function binding(db) {
  return {
    prepare(sql) {
      const statement = db.prepare(sql);
      let args = [];
      return {
        bind(...values) { args = values; return this; },
        first: () => statement.get(...args),
        run: () => ({ meta: statement.run(...args) }),
      };
    },
    batch(statements) {
      db.exec("BEGIN");
      try {
        statements.forEach(statement => statement.run());
        db.exec("COMMIT");
      } catch (error) {
        db.exec("ROLLBACK");
        throw error;
      }
    },
  };
}

test("Google login, repeat sign-in, revocation, expiry and account deletion", async t => {
  const db = new DatabaseSync(":memory:");
  t.after(() => db.close());
  migrate(db);
  const env = { DB: binding(db), GOOGLE_CLIENT_ID: "test", GOOGLE_CLIENT_SECRET: "dummy" };
  const origin = "http://localhost:8788";
  const call = (path, cookie = "", method = "POST", source = origin) => auth({
    env, params: { action: path.split("?")[0] },
    request: new Request(origin + "/api/auth/" + path, { method, headers: { cookie, origin: source } }),
  });
  const session = async cookie => (await (await call("session", cookie, "GET")).json()).signedIn;
  const algorithm = { name: "RSASSA-PKCS1-v1_5", hash: "SHA-256" };
  const pair = await crypto.subtle.generateKey({
    ...algorithm, modulusLength: 2048, publicExponent: new Uint8Array([1, 0, 1]),
  }, true, ["sign", "verify"]);
  const jwk = await crypto.subtle.exportKey("jwk", pair.publicKey);
  const encode = obj => Buffer.from(JSON.stringify(obj)).toString("base64url");
  let params;
  let override;
  t.mock.method(globalThis, "fetch", async (url, options) => {
    if (url === "https://www.googleapis.com/oauth2/v3/certs") {
      return Response.json({ keys: [{ ...jwk, kid: "test", use: "sig" }] });
    }
    assert.equal(url, "https://oauth2.googleapis.com/token");
    const verifier = new URLSearchParams(options.body).get("code_verifier");
    const challenge = await crypto.subtle.digest("SHA-256", Buffer.from(verifier));
    assert.equal(Buffer.from(challenge).toString("base64url"), params.get("code_challenge"));
    const now = Math.floor(Date.now() / 1000);
    const payload = encode({
      iss: "https://accounts.google.com", aud: "test", sub: "player", nonce: params.get("nonce"),
      iat: now, exp: now + 300, ...override,
    });
    const data = encode({ alg: "RS256", kid: "test" }) + "." + payload;
    const signature = await crypto.subtle.sign(algorithm, pair.privateKey, Buffer.from(data));
    return Response.json({
      token_type: "Bearer", access_token: "dummy",
      id_token: data + "." + Buffer.from(signature).toString("base64url"),
    });
  });
  async function login(changes) {
    override = changes;
    const start = await call("login");
    params = new URL(start.headers.get("Location")).searchParams;
    const flow = start.headers.get("Set-Cookie").split(";")[0];
    const callback = "callback?code=test&state=";
    const mismatch = await call(callback + "wrong", flow, "GET");
    assert.equal(mismatch.headers.get("Location"), "/?login=failed");
    const response = await call(callback + params.get("state"), flow, "GET");
    if (changes) {
      assert.equal(response.headers.get("Location"), "/?login=failed");
      return;
    }
    assert.equal(response.headers.get("Location"), "/?login=success");
    const cookie = response.headers.getSetCookie()[1];
    assert.match(cookie, /Secure; HttpOnly; SameSite=Lax/);
    return cookie.split(";")[0];
  }
  await login({ aud: "wrong" });
  await login({ nonce: "wrong" });
  assert.equal(db.prepare("SELECT count(*) n FROM users").get().n, 0);
  const first = await login();
  const second = await login();
  assert.equal(db.prepare("SELECT count(*) n FROM users").get().n, 1);
  assert.equal(await session(first), true);
  assert.equal((await call("delete", first, "POST", "https://example.org")).status, 403);
  assert.equal((await call("delete", first, "GET")).status, 405);
  assert.equal((await call("logout", first)).status, 200);
  assert.equal(await session(first), false);
  assert.equal(await session(second), true);
  db.exec("UPDATE sessions SET expires_at=0");
  assert.equal(await session(second), false);
  assert.equal((await call("delete", second)).status, 401);
  const third = await login();
  assert.equal((await call("delete", await login())).status, 200);
  assert.equal(await session(third), false);
  assert.equal(db.prepare("SELECT count(*) n FROM users").get().n, 0);
});

import { onRequest as save } from "../functions/api/save.js";
import { digest } from "../functions/_session.js";

test("cloud saves require the current user and revision", async t => {
  const db = new DatabaseSync(":memory:");
  t.after(() => db.close());
  migrate(db);
  const env = { DB: binding(db) };
  db.exec("INSERT INTO users(id) VALUES ('one'),('two')");
  for (const user of ["one", "two"]) {
    db.prepare("INSERT INTO sessions VALUES (?,?,unixepoch()+60)").run(await digest(user), user);
  }
  const origin = "https://stardust.jklafka.cloud";
  const call = (user, value, source = origin) => {
    const body = JSON.stringify(value);
    const headers = { Cookie: "__Host-stardust=" + user, Origin: source };
    if (body) headers["Content-Length"] = String(Buffer.byteLength(body));
    return save({ env, request: new Request(origin + "/api/save", {
      method: body ? "PUT" : "GET", headers, body,
    }) });
  };
  const data = { "stardust-game": '{"v":3,"mode":"tetris"}', "stardust-best": "64" };
  const first = { user: "one", revision: 0, data };
  assert.equal((await call("unknown")).status, 401);
  assert.equal((await call("one", first, "https://example.org")).status, 403);
  assert.equal((await call("two", first)).status, 400);
  assert.equal((await call("one", { ...first, data: {} })).status, 400);
  assert.equal((await call("one", first)).status, 200);
  assert.equal((await call("one", first)).status, 409);
  assert.equal((await (await call("two")).json()).data, null);
  const next = await (await call("one")).json();
  assert.deepEqual(next, { ...first, revision: 1 });
  assert.equal((await call("one", next)).status, 200);
  assert.equal((await call("one", next)).status, 409);
});

import { mergeStats } from "../web/www/cloud.js";

test("account statistics merge repeated and divergent device histories once", () => {
  const a = "a".repeat(32) + ":4x4";
  const b = "b".repeat(32) + ":4x4";
  const row = { games: 2, wins: 1, moves: 400, highest: 11 };
  const older = JSON.stringify({ [a]: row });
  const newer = JSON.stringify({ [a]: { ...row, moves: 500 }, [b]: row });
  const merged = mergeStats(older, newer, older, "bad", '{"invalid":null}');
  assert.deepEqual(Object.keys(merged), [a, b]);
  assert.deepEqual(merged[a], { ...row, moves: 500 });
  assert.deepEqual(merged[b], row);
});

import { AsyncLocalStorage } from "node:async_hooks";
import { mergeSaves, setTree } from "../web/www/cloud.js";

const costs = { scale: 0, fusion: 100, botany: 100, minerals: 250 };
const refunds = { notes: 100 };
setTree(costs, refunds);

const unlocks = (dust, ...unlocked) => JSON.stringify({ v: 1, dust, unlocked });
const ledger = (base, earned, unlocked = {}, debt = 0) =>
  JSON.stringify({ v: 1, base, earned, unlocked: { scale: 0, ...unlocked }, debt });
const board = (score, extra) => JSON.stringify({ v: 3, mode: "small", board: [1], score, moves: score, ...extra });
const tree = data => {
  const { dust, unlocked } = JSON.parse(data["stardust-unlocks"]);
  return [dust, ...unlocked];
};
const A = "a".repeat(32);
const B = "b".repeat(32);

test("merging saves is commutative, associative and idempotent", () => {
  const saves = [
    {},
    { "stardust-game": board(5), "stardust-best": "50" },
    { "stardust-game": board(5, { won: true }), "stardust-colors": "latte", "stardust-unlocks": unlocks(40, "scale", "notes") },
    { "stardust-game": board(9), "stardust-played": '{"at":7,"of":"stale"}', "stardust-best": "20", "stardust-best-large": "9" },
    { "stardust-game": board(1), "stardust-played": '{"at":8,"of":"stale"}', "stardust-theme": "botany",
      "stardust-unlocks": unlocks(0, "scale", "botany"), "stardust-ledger": ledger(60, { [A]: 20 }, { botany: 100 }, 20) },
    { "stardust-game": board(2), "stardust-unlocks": unlocks(30, "scale", "fusion"),
      "stardust-ledger": ledger(60, { [A]: 10, [B]: 60 }, { fusion: 100 }),
      "stardust-stats": JSON.stringify({ [B + ":small"]: { games: 1, moves: 2, wins: 0, highest: 3 } }) },
    { "stardust-game": board(3), "stardust-unlocks": "broken", "stardust-stats": "broken",
      "stardust-ledger": '{"v":1,"base":-5,"earned":{"x":9},"unlocked":null}' },
  ];
  const text = (...parts) => JSON.stringify(mergeSaves(...parts));
  for (const a of saves) {
    assert.equal(text(a, a), text(a));
    assert.equal(text(mergeSaves(a)), text(a));
    for (const b of saves) {
      assert.equal(text(a, b), text(b, a));
      assert.equal(text(mergeSaves(a, b), b), text(a, b));
      for (const c of saves) {
        assert.equal(text(mergeSaves(a, b), c), text(a, mergeSaves(b, c)));
        assert.equal(text(mergeSaves(a, b), c), text(a, b, c));
      }
    }
  }
});

test("stardust counts each device once and never comes from merging", () => {
  // Two devices convert the same older save, then one earns as an older page.
  const shared = { "stardust-unlocks": unlocks(150, "scale") };
  const richer = { "stardust-unlocks": unlocks(80, "scale", "fusion") };
  assert.deepEqual(tree(mergeSaves(shared, shared)), [150, "scale"]);
  assert.deepEqual(tree(mergeSaves(shared, richer)), [80, "scale", "fusion"]);

  // Both spend the same 100 offline: both themes stay, and earnings cover the gap.
  const one = { "stardust-unlocks": unlocks(0, "scale", "fusion"), "stardust-ledger": ledger(100, {}, { fusion: 100 }) };
  const two = { "stardust-unlocks": unlocks(0, "scale", "botany"), "stardust-ledger": ledger(100, {}, { botany: 100 }) };
  const both = mergeSaves(one, two);
  assert.deepEqual(tree(both), [0, "scale", "fusion", "botany"]);
  assert.equal(JSON.parse(both["stardust-ledger"]).debt, 100);
  const earned = { "stardust-ledger": ledger(100, { [A]: 70, [B]: 60 }) };
  assert.deepEqual(tree(mergeSaves(both, earned)), [30, "scale", "fusion", "botany"]);

  // An older page earns 30 on top of the debt, and rewrites only the old key.
  const old = { ...both, "stardust-unlocks": unlocks(30, "scale", "fusion", "botany") };
  const caught = mergeSaves(old, both);
  assert.equal(JSON.parse(caught["stardust-ledger"]).base, 130);
  assert.deepEqual(tree(caught), [0, "scale", "fusion", "botany"]);
  assert.deepEqual(mergeSaves(caught, old, both), caught);

  // An older page still open from before a theme was bought doesn't mint its price.
  const bought = { "stardust-unlocks": unlocks(50, "scale", "fusion"), "stardust-ledger": ledger(150, {}, { fusion: 100 }) };
  const stale = { ...bought, "stardust-unlocks": unlocks(150, "scale") };
  assert.deepEqual(tree(mergeSaves(stale, bought)), [50, "scale", "fusion"]);
});

test("a retired theme is refunded once, from old and new saves", () => {
  const old = { "stardust-unlocks": unlocks(5, "scale", "notes", "notes") };
  const once = mergeSaves(old);
  assert.deepEqual(tree(once), [105, "scale"]);
  // An older page refunds it itself and drops the id. That's the same refund.
  const byOldPage = { "stardust-unlocks": unlocks(105, "scale") };
  assert.deepEqual(mergeSaves(once, old, byOldPage, once), once);
  // A theme retired after the ledger existed.
  const later = { "stardust-unlocks": unlocks(5, "scale", "notes"), "stardust-ledger": ledger(85, { [A]: 20 }, { notes: 100 }) };
  assert.deepEqual(tree(mergeSaves(later)), [105, "scale"]);
  assert.deepEqual(tree(mergeSaves(later, mergeSaves(later))), [105, "scale"]);
});

test("the latest game wins with its theme and colors", () => {
  const older = mergeSaves({ "stardust-game": board(900), "stardust-theme": "fusion", "stardust-colors": "latte" });
  const at = (save, time) => {
    // Stamp by merging: a stale fingerprint counts as one after its time.
    return mergeSaves({ ...save, "stardust-played": JSON.stringify({ at: time, of: "" }) });
  };
  const newer = at({ "stardust-game": board(4), "stardust-theme": "botany" }, 10);
  const merged = mergeSaves(older, newer);
  assert.equal(merged["stardust-game"], newer["stardust-game"]);
  assert.equal(merged["stardust-theme"], "botany");
  assert.equal(merged["stardust-colors"], undefined);
  // An older page plays on without a new time: later than the game it continued,
  // earlier than play that was timed after it.
  const continued = { ...newer, "stardust-game": board(2) };
  assert.equal(mergeSaves(newer, continued)["stardust-game"], board(2));
  assert.equal(mergeSaves(continued, at(older, 50))["stardust-game"], board(900));
});

test("a save from the removed Tetris mode never beats a board", () => {
  const id = A + ":tetris";
  const tetris = {
    "stardust-game": '{"v":3,"mode":"tetris"}', "stardust-played": '{"at":900,"of":""}', "stardust-theme": "fusion",
    "stardust-best-tetris": "700", "stardust-stats": JSON.stringify({ [id]: { games: 1, moves: 2, wins: 0, highest: 3 } }),
  };
  const real = { "stardust-game": board(4), "stardust-theme": "botany" };
  const merged = mergeSaves(tetris, real);
  assert.deepEqual(mergeSaves(real, tetris, merged), merged);
  assert.equal(merged["stardust-game"], board(4));
  assert.equal(merged["stardust-theme"], "botany");
  assert.equal(merged["stardust-best-tetris"], "700"); // Kept, in case it returns.
  assert.equal(JSON.parse(merged["stardust-stats"])[id].highest, 3);
  assert.equal(mergeSaves(tetris)["stardust-game"], tetris["stardust-game"]);
});

test("an older page's Tetris can't take a board from the cloud's other devices", async t => {
  const home = await household(t);
  const phone = await home.device().open();
  await phone.link("me", never);
  await phone.open();
  phone.play(40);
  await phone.sync();
  const tetris = '{"v":3,"mode":"tetris"}';
  // As an older page leaves it: Tetris is the account's latest game.
  home.db.prepare("UPDATE saved_games SET revision=revision+1, snapshot=?").run(
    JSON.stringify({ ...home.cloud(), "stardust-game": tetris, "stardust-played": '{"at":9999999999999,"of":""}' }));
  await phone.sync();
  await phone.sync();
  assert.equal(phone.getItem("stardust-game"), board(40));
  assert.equal(home.cloud()["stardust-game"], board(40));
});

// Browsers as cloud.js sees them, each with its own copy of the module and
// its own storage, talking to the real save handler.
const running = new AsyncLocalStorage();
let loading;
let copies = 0;
const browser = () => running.getStore() ?? loading;
const globals = {
  localStorage: () => browser().storage,
  location: () => ({ reload() { browser().reloads++; } }),
  document: () => ({ hidden: false, getElementById: () => ({}), addEventListener() {} }),
  window: () => ({ addEventListener() {} }),
  navigator: () => ({ onLine: false }), // Leaves no upload timers behind.
};

async function household(t) {
  for (const [name, get] of Object.entries(globals)) {
    const real = Object.getOwnPropertyDescriptor(globalThis, name);
    Object.defineProperty(globalThis, name, { configurable: true, get });
    t.after(() => real ? Object.defineProperty(globalThis, name, real) : delete globalThis[name]);
  }
  const db = new DatabaseSync(":memory:");
  t.after(() => db.close());
  migrate(db);
  const env = { DB: binding(db) };
  db.exec("INSERT INTO users(id) VALUES ('me')");
  db.prepare("INSERT INTO sessions VALUES (?,?,unixepoch()+600)").run(await digest("token"), "me");
  const origin = "https://stardust.jklafka.cloud";
  t.mock.method(globalThis, "fetch", async (path, options = {}) => {
    const device = browser();
    if (device.offline) throw new TypeError("offline");
    const headers = { Cookie: "__Host-stardust=" + device.token, Origin: origin };
    if (options.body) headers["Content-Length"] = String(Buffer.byteLength(options.body));
    device.requests.push(options.method || "GET");
    await device.gate;
    return save({ env, request: new Request(origin + path, { method: options.method, body: options.body, headers }) });
  });
  return {
    db,
    cloud: () => JSON.parse(db.prepare("SELECT snapshot FROM saved_games").get().snapshot),
    device(stored = {}) {
      const values = new Map(Object.entries(stored));
      const device = {
        values, token: "token", offline: false, reloads: 0, requests: [], shown: [], busy: false,
        storage: {
          getItem: name => values.get(name) ?? null,
          setItem: (name, value) => void values.set(name, String(value)),
          removeItem: name => void values.delete(name),
          key: i => [...values.keys()][i],
          get length() { return values.size; },
        },
        // Loads the page: a fresh copy of the module over the same storage.
        async open() {
          loading = device;
          const module = await import("../web/www/cloud.js?copy=" + ++copies);
          for (const name of Object.keys(module)) {
            device[name] = typeof module[name] !== "function" ? module[name]
              : (...args) => running.run(device, () => module[name](...args));
          }
          device.setTree(costs, refunds);
          device.startCloud({ busy: () => device.busy, changed: replace => device.shown.push(replace) });
          await device.sync();
          return device;
        },
        profile: () => JSON.parse(values.get("stardust-player-me")),
        play(score) { device.setItem("stardust-game", board(score)); },
      };
      return device;
    },
  };
}
const never = () => assert.fail("asked");

test("devices sync offline work, and uploads at the same moment both land", async t => {
  const home = await household(t);
  const phone = await home.device().open();
  await phone.link("me", never); // Nothing played as a guest, so no question.
  assert.equal(phone.reloads, 1);
  await phone.open();
  phone.play(1);
  phone.saveUnlocks(150, ["scale"]);
  await phone.sync();
  const laptop = await home.device().open();
  await laptop.link("me", never);
  await laptop.open();
  assert.deepEqual(laptop.loadUnlocks(), { dust: 150, unlocked: ["scale"] });

  phone.offline = laptop.offline = true;
  assert.equal(phone.saveUnlocks(10, ["scale", "fusion"]), 60);
  phone.setItem("stardust-best", "300");
  phone.recordMoves("small", 3, true, false, 4);
  laptop.saveUnlocks(40, ["scale", "botany"]);
  laptop.setItem("stardust-best", "200");
  laptop.recordMoves("small", 4, true, true, 5);
  laptop.play(77);
  await Promise.all([phone.sync(), laptop.sync()]);
  assert.equal(phone.profile().dirty, true);

  // Both send their first upload before either is answered.
  phone.offline = laptop.offline = false;
  let open;
  phone.gate = laptop.gate = new Promise(resolve => open = resolve);
  phone.requests.length = laptop.requests.length = 0;
  const uploads = [phone.sync(), laptop.sync()];
  open();
  await Promise.all(uploads);
  assert.deepEqual([phone, laptop].map(d => d.requests.join()).sort(), ["PUT", "PUT,GET,PUT"]);
  await phone.sync();
  await laptop.sync();
  for (const device of [phone, laptop]) {
    assert.deepEqual(mergeSaves(device.profile().data), mergeSaves(home.cloud()));
    assert.equal(device.profile().dirty, false);
    assert.deepEqual(device.loadUnlocks(), { dust: 0, unlocked: ["scale", "fusion", "botany"] });
    assert.equal(device.getItem("stardust-best"), "300");
    assert.deepEqual(device.totals("small"), { games: 2, moves: 7, wins: 1, highest: 5 });
    assert.equal(device.getItem("stardust-game"), board(77));
  }
  // In agreement, a look costs one request and uploads nothing.
  phone.requests.length = 0;
  await phone.sync();
  assert.deepEqual(phone.requests, ["GET"]);
});

test("a board with unsynced moves stays, and the next move makes it the latest", async t => {
  const home = await household(t);
  const phone = await home.device().open();
  await phone.link("me", never);
  await phone.open();
  phone.play(1);
  await phone.sync();
  const laptop = await home.device().open();
  await laptop.link("me", never);
  await laptop.open();

  // With nothing unsynced, a newer board is shown at once.
  phone.play(2);
  await phone.sync();
  await laptop.sync();
  assert.deepEqual(laptop.shown, [true]);

  // A clock an hour slow still makes later moves later.
  const real = Date.now;
  t.after(() => Date.now = real);
  Date.now = () => real() - 3600000;
  laptop.play(3);
  Date.now = real;
  await laptop.sync();
  await phone.sync();
  assert.equal(phone.getItem("stardust-game"), board(3));

  laptop.offline = true;
  laptop.setItem("stardust-theme", "scale");
  laptop.play(4);
  await new Promise(done => setTimeout(done, 5));
  phone.setItem("stardust-theme", "fusion");
  phone.play(50);
  await phone.sync();
  laptop.offline = false;
  laptop.shown.length = 0;
  await laptop.sync();
  assert.deepEqual(laptop.shown, [false]); // The board on screen stays,
  assert.equal(home.cloud()["stardust-game"], board(50)); // the latest is kept,
  laptop.play(5); // and moving on makes this one the latest, with its theme.
  await laptop.sync();
  assert.equal(home.cloud()["stardust-game"], board(5));
  assert.equal(home.cloud()["stardust-theme"], "scale");

  // A slide also keeps its board.
  phone.busy = true;
  phone.shown.length = 0;
  await phone.sync();
  assert.deepEqual(phone.shown, [false]);
  phone.play(50); // The player goes on with it.
  await phone.sync();
  assert.equal(home.cloud()["stardust-game"], board(50));
});

test("guest progress is asked about once and merges once", async t => {
  const home = await household(t);
  const guest = {
    "stardust-game": board(12), "stardust-best": "12", "stardust-unlocks": unlocks(130, "scale"), "stardust-sound": "off",
  };
  const phone = await home.device(guest).open();
  assert.match(await phone.link("me", async () => null), /guest/); // Closed without an answer.
  assert.equal(phone.values.has("stardust-active"), false);
  let asked = 0;
  await phone.link("me", async () => { asked++; return true; });
  await phone.open();
  assert.equal(phone.getItem("stardust-game"), board(12));
  assert.equal(home.cloud()["stardust-sound"], undefined);
  for (const [name, value] of Object.entries(guest)) assert.equal(phone.values.get(name), value);

  // Earn as the account, sign out, earn as a guest, and sign in again.
  phone.saveUnlocks(20, ["scale", "fusion"]);
  await phone.sync();
  phone.disconnect();
  await phone.open();
  assert.deepEqual(phone.loadUnlocks(), { dust: 130, unlocked: ["scale"] });
  phone.saveUnlocks(5, ["scale"]);
  for (let i = 0; i < 2; i++) {
    await phone.link("me", never);
    await phone.open();
    assert.deepEqual(phone.loadUnlocks(), { dust: 55, unlocked: ["scale", "fusion"] });
    phone.disconnect();
    await phone.open();
  }
  assert.equal(asked, 1);

  // No keeps a guest's progress out, now and later.
  const shared = await home.device(guest).open();
  await shared.link("me", async () => false);
  await shared.open();
  shared.disconnect();
  await shared.open();
  assert.equal(shared.getItem("stardust-game"), board(12));
  await shared.link("me", never);

  // Colors alone aren't progress.
  const visitor = await home.device({ "stardust-colors": "latte", "stardust-unlocks": unlocks(0, "scale"),
    "stardust-game": board(0) }).open();
  await visitor.link("me", never);
  assert.equal(visitor.reloads, 1);
});

test("older pages and expired sessions keep every change", async t => {
  const home = await household(t);
  // A device linked by the older page, with an upload still waiting.
  const linked = {
    "stardust-active": "me",
    "stardust-player-me": JSON.stringify({ user: "me", revision: 0, dirty: true, data: {
      "stardust-game": board(8), "stardust-unlocks": unlocks(10, "scale", "fusion", "notes") } }),
  };
  const phone = await home.device(linked).open();
  assert.deepEqual(phone.loadUnlocks(), { dust: 110, unlocked: ["scale", "fusion"] });
  assert.equal(phone.saveUnlocks(7, ["scale", "fusion"]), 117);
  await phone.sync();

  // An older page replaces the cloud save with one that lacks everything new.
  const write = data => home.db.prepare("UPDATE saved_games SET revision=revision+1, snapshot=?").run(JSON.stringify(data));
  write({ "stardust-game": board(9), "stardust-unlocks": unlocks(12, "scale", "botany") });
  await phone.sync();
  assert.equal(phone.getItem("stardust-game"), board(9)); // Nothing was unsynced here, so it's newer.
  for (let i = 0; i < 3; i++) await phone.sync();
  assert.deepEqual(tree(home.cloud()), [17, "scale", "fusion", "botany"]);

  // An older page that read the new save earns 4 and keeps the ledger as it was.
  write({ ...home.cloud(), "stardust-unlocks": unlocks(21, "scale", "fusion", "botany") });
  for (let i = 0; i < 3; i++) await phone.sync();
  assert.equal(phone.loadUnlocks().dust, 21);

  phone.token = "expired";
  phone.play(30);
  await phone.sync();
  assert.equal(phone.signedOut(), true);
  assert.equal(phone.profile().dirty, true);
  phone.token = "token";
  assert.match(await phone.link("me", never), /sync automatically/);
  assert.equal(home.cloud()["stardust-game"], board(30));

  // Another account's session never mixes with this one.
  home.db.exec("INSERT INTO users(id) VALUES ('you')");
  home.db.prepare("INSERT INTO sessions VALUES (?,?,unixepoch()+600)").run(await digest("yours"), "you");
  phone.token = "yours";
  phone.play(31);
  await phone.sync();
  assert.equal(phone.signedOut(), true);
  assert.match(await phone.link("you", never), /Another account/);
  assert.equal(home.db.prepare("SELECT count(*) n FROM saved_games").get().n, 1);
  assert.equal(home.cloud()["stardust-game"], board(30));
});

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

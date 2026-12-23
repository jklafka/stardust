// Guests keep the original keys. Each linked account has its own local copy,
// including edits made offline and the last acknowledged server revision.
// Copies of an account merge on their own: see mergeSaves.
const active = "stardust-active";
const key = user => "stardust-player-" + user;
const GAME = "stardust-game";
const PLAYED = "stardust-played";
const UNLOCKS = "stardust-unlocks";
const LEDGER = "stardust-ledger";
// The board in progress and the look it's played in. They travel together,
// because boards can't be combined.
const BUNDLE = [GAME, "stardust-theme", "stardust-colors"];
// The keys an account holds. functions/api/save.js accepts the same ones.
const SAVED = /^stardust-(game|played|stats|theme|colors|unlocks|ledger|best(-[a-z0-9-]+)?)$/;

let profile;
let timer;
let running;
let lookAgain = false;
let expired = false; // The browser is signed out, or signed in to another account.
let volatile = false;
let held = null; // The bundle on screen, while a newer one waits in the profile.
let hooks = { busy: () => false, changed() {} };

try {
  const user = localStorage.getItem(active);
  const saved = user && JSON.parse(localStorage.getItem(key(user)));
  if (saved?.user === user && saved?.data) {
    profile = saved;
    profile.unsynced ??= Boolean(profile.dirty);
  }
} catch {
  // The game also runs when storage is blocked.
}

export function getItem(name) {
  return profile ? profile.data[name] ?? null : localStorage.getItem(name);
}

function cache() {
  try {
    if (localStorage.getItem(active) !== profile.user) return;
    localStorage.setItem(key(profile.user), JSON.stringify(profile));
    volatile = false;
  } catch {
    volatile = true;
  }
}

function write(name, value) {
  if (!profile) return localStorage.setItem(name, value);
  if (profile.data[name] === value) return;
  profile.data[name] = value;
  profile.dirty = true;
  cache();
  schedule();
}

// Saves a value. A new game, theme or colors counts as play, which decides
// whose board wins a merge. Pass played = false for a save the player didn't
// cause, such as the fresh board of a first visit.
export function setItem(name, value, played = true) {
  if (!BUNDLE.includes(name)) return write(name, value);
  const kept = played && keepScreen();
  if (!kept && getItem(name) === value) return;
  write(name, value);
  if (played) return stamp();
  // Not play, so an earlier game's time doesn't apply to it.
  if (profile) {
    delete profile.data[PLAYED];
    cache();
  } else {
    localStorage.removeItem(PLAYED);
  }
}

// The player went on with the board on screen, so it wins over the one that
// was waiting. Returns whether one was.
function keepScreen() {
  if (!held) return false;
  for (const name of BUNDLE) {
    if (held[name] === undefined) delete profile.data[name];
    else profile.data[name] = held[name];
  }
  held = null;
  return true;
}

// Play is always stamped later than anything this copy has seen, so a slow
// clock can't make new moves look older than the game they continue. The skew,
// measured from the server's replies, corrects a clock that is plainly wrong.
function stamp() {
  const data = Object.fromEntries(BUNDLE.concat(PLAYED).map(name => [name, getItem(name) ?? undefined]));
  const at = Math.max(Date.now() + (profile?.skew || 0), playedAt(data) + 1);
  if (profile) profile.unsynced = true;
  write(PLAYED, JSON.stringify({ at, of: fingerprint(data) }));
}

/* Merging */

// What each theme costs, and what each retired one did, by id. The page sets
// them from the game file before anything merges.
let costs = Object.create(null);
let refunds = Object.create(null);

export function setTree(live, retired) {
  costs = Object.assign(Object.create(null), live);
  refunds = Object.assign(Object.create(null), retired);
}

const parse = text => {
  try {
    return JSON.parse(text);
  } catch {
    return null;
  }
};
const count = value => Number.isSafeInteger(value) && value >= 0 ? value : 0;
const sum = map => Object.values(map).reduce((total, n) => total + n, 0);
const sorted = map => Object.fromEntries(Object.entries(map).sort(([a], [b]) => a < b ? -1 : 1));

// Stardust and unlocked themes.
//
// "stardust-unlocks" keeps the form older pages read and write: a balance and
// a list of ids. "stardust-ledger" says where that balance comes from, in
// parts that can merge:
//   base      Everything earned before counters existed. Merges by maximum, so
//             copies that share a history count it once. Older histories that
//             really were separate can't be told apart from shared ones, so
//             the larger counts.
//   earned    Lifetime earnings per installation. Each only grows and only its
//             own installation adds to it, so the maximum per id is the latest.
//   unlocked  Every theme unlocked, with the price paid. Merges by union.
//   debt      How far the themes cost more than was earned, after two offline
//             devices spent the same stardust. Recomputed, never merged.
// The balance is base + earned - prices, and at least 0. Maximum and union give
// the same answer in any order and any number of times, so merging can't lose a
// theme or mint stardust.
//
// The ledger is a key of its own because an older cached page rewrites the
// whole unlocks value, but leaves keys it doesn't know alone. What it earned
// is then the difference between the two, and goes to the base. That is a
// function of the saved values, so every device that sees it agrees on it.
//
// A retired theme's price stays in the total and is no longer subtracted.
// That is its refund, and it can't happen twice.
function readTree(data) {
  const state = { base: 0, earned: Object.create(null), unlocked: Object.create(null) };
  const ledger = parse(data[LEDGER]);
  if (ledger?.v === 1) {
    state.base = count(ledger.base);
    for (const [id, n] of Object.entries(ledger.earned || {})) {
      if (/^[0-9a-f]{32}$/.test(id)) state.earned[id] = count(n);
    }
    for (const [id, cost] of Object.entries(ledger.unlocked || {})) state.unlocked[id] = count(cost);
  }
  const value = parse(data[UNLOCKS]);
  if (value?.v === 1 && Number.isInteger(value.dust) && value.dust >= 0 && Array.isArray(value.unlocked)) {
    // Only the ids in the value count here. A tab left open since before a
    // theme was bought still has the stardust that paid for it.
    let total = value.dust - count(ledger?.debt);
    for (const id of new Set(value.unlocked)) {
      const cost = state.unlocked[id] ?? costs[id] ?? refunds[id];
      if (cost === undefined) continue;
      state.unlocked[id] = cost;
      total += cost;
    }
    state.base = Math.max(state.base, total - sum(state.earned));
  }
  for (const id of Object.keys(refunds)) delete state.unlocked[id];
  return state;
}

function balance(state) {
  return state.base + sum(state.earned) - sum(state.unlocked);
}

const spendable = state => Math.min(Math.max(balance(state), 0), 0xffffffff);

// Unlocked ids in the tree's order, then any from a newer release.
function idsOf(state) {
  const known = Object.keys(costs).filter(id => id in state.unlocked);
  return known.concat(Object.keys(state.unlocked).filter(id => !(id in costs)).sort());
}

function treeValues(state) {
  return {
    [UNLOCKS]: JSON.stringify({ v: 1, dust: spendable(state), unlocked: idsOf(state) }),
    [LEDGER]: JSON.stringify({
      v: 1,
      base: state.base,
      earned: sorted(state.earned),
      unlocked: sorted(state.unlocked),
      debt: Math.max(-balance(state), 0),
    }),
  };
}

const treeData = () => ({ [UNLOCKS]: getItem(UNLOCKS), [LEDGER]: getItem(LEDGER) });

export function loadUnlocks() {
  const state = readTree(treeData());
  return { dust: spendable(state), unlocked: idsOf(state) };
}

// Adds stardust just earned and any newly unlocked ids. Returns the balance,
// which is lower than the game's while a debt is being worked off.
export function saveUnlocks(earned, ids) {
  const state = readTree(treeData());
  if (earned > 0) state.earned[counter()] = (state.earned[counter()] || 0) + earned;
  for (const id of ids) state.unlocked[id] ??= costs[id] ?? 0;
  for (const [name, value] of Object.entries(treeValues(state))) write(name, value);
  return spendable(state);
}

// A short hash of the bundle, kept with the time it was played.
function fingerprint(data) {
  let hash = 0x811c9dc5;
  for (const char of JSON.stringify(BUNDLE.map(name => data[name] ?? null))) {
    hash = Math.imul(hash ^ char.codePointAt(0), 0x01000193);
  }
  return (hash >>> 0).toString(16);
}

// When a save's bundle was last played, or 0 if it never said. An older page
// changes the game without changing the time. The fingerprint shows that, and
// the game then counts as just after the one it continued.
function playedAt(data) {
  const saved = parse(data[PLAYED]);
  const at = count(saved?.at);
  return at && saved.of !== fingerprint(data) ? at + 1 : at;
}

// The Tetris mode was removed. Its saves have no board, so any real one beats
// them, and an older page that still has it can't take a board away.
const noBoard = data => parse(data?.[GAME])?.mode === "tetris";

// Orders bundles by play time. Ties, such as two old saves with no time, go to
// the higher score, and then to a fixed order so that every device agrees.
function newer(a, b) {
  const text = data => JSON.stringify(BUNDLE.map(name => data[name] ?? null));
  const score = data => count(parse(data[GAME])?.score);
  const difference = noBoard(b) - noBoard(a) || playedAt(a) - playedAt(b) || score(a) - score(b);
  return difference > 0 || (difference === 0 && text(a) >= text(b)) ? a : b;
}

// Merges copies of a save. The result doesn't depend on their order, or on how
// often one is included, and has one form, so equal saves have equal text.
export function mergeSaves(...saves) {
  saves = saves.filter(Boolean);
  const result = {};
  const games = saves.filter(data => data[GAME]);
  if (games.length) {
    const latest = games.reduce(newer);
    for (const name of BUNDLE) if (latest[name] !== undefined) result[name] = latest[name];
    const at = playedAt(latest);
    if (at) result[PLAYED] = JSON.stringify({ at, of: fingerprint(result) });
  }
  if (saves.some(data => data[statsKey])) {
    result[statsKey] = JSON.stringify(sorted(mergeStats(...saves.map(data => data[statsKey]))));
  }
  if (saves.some(data => data[UNLOCKS] || data[LEDGER])) {
    const all = readTree({});
    for (const state of saves.map(readTree)) {
      all.base = Math.max(all.base, state.base);
      for (const [id, n] of Object.entries(state.earned)) all.earned[id] = Math.max(all.earned[id] || 0, n);
      for (const [id, cost] of Object.entries(state.unlocked)) {
        all.unlocked[id] = Math.min(all.unlocked[id] ?? Infinity, cost);
      }
    }
    Object.assign(result, treeValues(all));
  }
  const bests = Object.create(null);
  for (const [name, value] of saves.flatMap(data => Object.entries(data))) {
    if (name.startsWith("stardust-best")) bests[name] = Math.max(bests[name] || 0, count(Number(value)));
  }
  for (const [name, best] of Object.entries(sorted(bests))) result[name] = String(best);
  return result;
}

const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const bundle = data => Object.fromEntries(BUNDLE.map(name => [name, data[name]]));

// A copy with nothing unsynced only repeats what the cloud had, so its board
// gives way to the cloud's, whatever the clocks say.
function withCloud(local, cloud) {
  if (local?.dirty || !cloud?.[GAME] || noBoard(cloud)) return mergeSaves(local?.data, cloud);
  return mergeSaves({ ...local?.data, [GAME]: undefined }, cloud);
}

// Takes in a merged save. Unlocks, bests and statistics apply at once. A newer
// board replaces the one on screen only if that has no unsynced play and
// nothing is moving. Otherwise it waits in the profile: the next move keeps the
// board on screen, and a reload shows the newer one.
function adopt(merged) {
  const before = profile.data;
  const replaced = BUNDLE.some(name => merged[name] !== before[name]);
  const replace = replaced && !held && !profile.unsynced && !hooks.busy();
  if (replaced && !replace) held ??= bundle(before);
  if (replaced) profile.unsynced = false;
  profile.data = merged;
  statistics = null;
  if (!same(mergeSaves(before), merged)) hooks.changed(replace);
}

/* Syncing */

function schedule() {
  if (!timer && !expired) timer = setTimeout(() => sync(false), 30000);
}

async function request(save) {
  const response = await fetch("/api/save", save ? {
    method: "PUT",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(save),
    keepalive: true,
    signal: AbortSignal.timeout(12000),
  } : { cache: "no-store", signal: AbortSignal.timeout(10000) });
  const skew = Date.parse(response.headers.get("Date")) - Date.now();
  if (profile && Number.isFinite(skew)) profile.skew = Math.abs(skew) > 60000 ? skew : 0;
  return response;
}

// Uploads changes, and with look also fetches newer ones. One runs at a time.
export function sync(look = true) {
  if (!profile) return Promise.resolve();
  lookAgain ||= look;
  running ??= run().catch(() => {
    // Changes stay in the local queue until the cloud can be reached.
  }).finally(() => {
    running = null;
    if (profile?.dirty && navigator.onLine) schedule();
    indicator();
  });
  return running;
}

async function run() {
  clearTimeout(timer);
  timer = null;
  // Another device can save between our fetch and our upload, so try a few
  // times. After that the changes wait for the next sync.
  for (let attempt = 0; attempt < 6; attempt++) {
    if (attempt > 1) await new Promise(done => setTimeout(done, Math.random() * 200 * attempt));
    if (!profile) return;
    let refused = false;
    if (profile.dirty && profile.data[GAME]) {
      const copy = { user: profile.user, revision: profile.revision, data: { ...profile.data } };
      const response = await request(copy);
      if (!profile) return;
      if (response.ok) {
        profile.revision = (await response.json()).revision;
        if (!profile) return;
        if (profile.data[PLAYED] === copy.data[PLAYED]) profile.unsynced = false;
        profile.dirty = !same(profile.data, copy.data);
        expired = lookAgain = false; // The upload also showed that nothing newer is there.
        cache();
        return;
      }
      if (response.status === 401) return void (expired = true);
      // 409: another device saved first. 400: perhaps another account signed in.
      if (response.status !== 409 && response.status !== 400) throw new Error("Save unavailable");
      refused = response.status === 400;
    } else if (!lookAgain) {
      return;
    }
    const response = await request();
    if (!profile) return;
    if (response.status === 401) return void (expired = true);
    if (!response.ok) throw new Error("Cloud unavailable");
    const remote = await response.json();
    if (!profile) return;
    expired = remote.user !== profile.user;
    if (expired) return;
    if (refused) throw new Error("Save refused");
    lookAgain = false;
    if (remote.revision !== profile.revision) {
      const merged = withCloud(profile, remote.data);
      profile.revision = remote.revision;
      profile.dirty = !same(mergeSaves(remote.data), merged);
      adopt(merged);
      cache();
    }
  }
}

function indicator() {
  document.getElementById("account-button").textContent =
    !profile ? "Account" : expired ? "Sign in again" : profile.dirty ? "Save pending" : "Account";
}

// changed(replace) is called after a merge, and busy() says whether the board
// can't be replaced now.
export function startCloud(page) {
  if (!profile) return;
  hooks = page;
  window.addEventListener("online", () => sync());
  window.addEventListener("pageshow", event => {
    if (!event.persisted) return;
    if (localStorage.getItem(active) !== profile?.user) location.reload();
    else sync();
  });
  window.addEventListener("pagehide", () => sync(false));
  document.addEventListener("visibilitychange", () => sync(!document.hidden));
  window.addEventListener("storage", event => {
    if (event.key === active && event.newValue !== profile?.user) location.reload();
    else if (profile && event.key === key(profile.user)) fromTab(parse(event.newValue));
  });
  sync();
}

// Another tab changed this account's copy. It's merged like another device's,
// so neither tab overwrites the other.
function fromTab(other) {
  if (!other?.data || other.user !== profile.user) return;
  const mine = mergeSaves(profile.data);
  const merged = mergeSaves(profile.data, other.data);
  const theirs = mergeSaves(other.data);
  const added = !same(theirs, merged);
  if (other.revision >= profile.revision) {
    profile.revision = other.revision;
    profile.dirty = other.dirty || added;
  } else {
    profile.dirty ||= !same(mine, merged);
  }
  adopt(merged);
  if (added) cache();
  if (profile.dirty) schedule();
}

export function disconnect(removedUser = null) {
  if (removedUser) localStorage.removeItem(key(removedUser));
  const user = localStorage.getItem(active);
  if (!user) return;
  localStorage.removeItem(active);
  clearTimeout(timer);
  profile = null;
  location.reload();
}

// What a guest has played or earned here. Colors alone don't count.
function guestProgress() {
  const data = {};
  for (let i = 0; i < localStorage.length; i++) {
    const name = localStorage.key(i);
    if (SAVED.test(name)) data[name] = localStorage.getItem(name);
  }
  const game = parse(data[GAME]);
  const state = readTree(data);
  const real = count(game?.moves) > 0 || count(game?.score) > 0 ||
    state.base + sum(state.earned) > 0 || sum(state.unlocked) > 0 ||
    Object.entries(data).some(([name, value]) => name.startsWith("stardust-best") && Number(value) > 0) ||
    Object.values(mergeStats(data[statsKey])).some(row => row.moves > 0);
  return real ? data : null;
}

export const linked = () => Boolean(profile);
export const signedOut = () => expired;

// Connects this browser to the account that just signed in, and returns what
// to tell the player. ask() resolves to whether to add the guest's progress,
// or null if the player didn't answer. The answer is kept with the account's
// local copy, so it's asked once. The guest's own keys are only read.
export async function link(user, ask) {
  if (profile) {
    if (profile.user === user) await sync();
    else expired = true;
    indicator();
    return describe(user);
  }
  const response = await request();
  if (!response.ok) throw new Error("Cloud unavailable");
  const remote = await response.json();
  if (remote.user !== user) throw new Error("Account changed");
  const stored = () => parse(localStorage.getItem(key(user)));
  let answer = stored()?.guest;
  if (guestProgress() && answer === undefined) {
    answer = await ask();
    if (answer === null) return "Signed in, still playing as a guest. Reopen Account to use your account’s save.";
  }
  // Read again, because the game or another tab may have changed them meanwhile.
  const cached = stored();
  const guest = answer ? guestProgress() : null;
  const data = mergeSaves(withCloud(cached, remote.data), guest);
  const dirty = !same(mergeSaves(remote.data), data);
  localStorage.setItem(key(user), JSON.stringify({
    user, data, revision: remote.revision, dirty, unsynced: dirty, guest: answer,
  }));
  localStorage.setItem(active, user);
  location.reload();
  return "Loading your account’s save…";
}

function describe(user) {
  if (user !== profile.user) {
    return "Another account is signed in. Return to the guest game, then reopen Account to use it.";
  }
  if (expired) return "Sign in again to sync. Your changes are saved on this device.";
  if (profile.dirty) return "Saved on this device. Upload pending.";
  if (held) return "Signed in. A newer game from another device loads when you reload the page. Your next move keeps this one instead.";
  return "Signed in. Your devices sync automatically.";
}

export function canLeave() {
  return (!volatile && !profile?.dirty) || confirm("Some changes have not synced. Sign out anyway?");
}

// Each installation has its own counters. Combining maxima per installation
// includes offline moves without counting the shared history twice.
export const statsKey = "stardust-stats";
const fields = ["games", "moves", "wins", "highest"];

export function mergeStats(...values) {
  const combined = Object.create(null);
  for (const value of values) {
    let records;
    try {
      records = JSON.parse(value);
    } catch {
      continue;
    }
    for (const [id, record] of Object.entries(records || {})) {
      if (!/^[0-9a-f]{32}:[a-z0-9-]+$/.test(id)) continue;
      if (!fields.every(k => Number.isSafeInteger(record?.[k]) && record[k] >= 0)) continue;
      const row = combined[id] ??= {};
      for (const k of fields) row[k] = Math.max(row[k] || 0, record[k]);
    }
  }
  return combined;
}

let device;
let statistics;

// This installation's counter id, one per account and one for guests.
function counter() {
  const idKey = "stardust-counter-" + (profile?.user || "guest");
  device ??= localStorage.getItem(idKey);
  if (!device) {
    const id = Array.from(crypto.getRandomValues(new Uint8Array(16)),
      byte => byte.toString(16).padStart(2, "0")).join("");
    localStorage.setItem(idKey, id);
    device = id;
  }
  return device;
}

export function recordMoves(mode, moves, first, won, highest) {
  try {
    statistics ??= mergeStats(getItem(statsKey));
    const row = statistics[counter() + ":" + mode] ??= { games: 0, moves: 0, wins: 0, highest: 0 };
    row.games += Number(first);
    row.moves += moves;
    row.wins += Number(won);
    row.highest = Math.max(row.highest, highest);
    setItem(statsKey, JSON.stringify(statistics));
  } catch {
    // A blocked or full store must never interrupt a move.
  }
}

export function totals(mode) {
  const result = { games: 0, moves: 0, wins: 0, highest: 0 };
  try {
    statistics ??= mergeStats(getItem(statsKey));
    for (const [id, row] of Object.entries(statistics)) {
      if (!id.endsWith(":" + mode)) continue;
      result.games += row.games;
      result.moves += row.moves;
      result.wins += row.wins;
      result.highest = Math.max(result.highest, row.highest);
    }
  } catch {
    // No saved counters.
  }
  return result;
}

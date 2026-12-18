// Guests keep the original keys. Each linked account has its own local copy,
// including edits made offline and the last acknowledged server revision.
const active = "stardust-active";
const key = user => "stardust-player-" + user;
let profile;
let timer;
let pending;
let conflict = false;
let volatile = false;

try {
  const user = localStorage.getItem(active);
  const saved = user && JSON.parse(localStorage.getItem(key(user)));
  if (saved?.user === user && saved?.data?.["stardust-game"]) profile = saved;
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

export function setItem(name, value) {
  if (!profile) return localStorage.setItem(name, value);
  if (profile.data[name] === value) return;
  profile.data[name] = value;
  profile.dirty = true;
  cache();
  schedule();
}

function schedule() {
  if (!timer && !conflict) timer = setTimeout(flush, 30000);
}

async function upload(save) {
  const response = await fetch("/api/save", {
    method: "PUT",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(save),
    keepalive: true,
    signal: AbortSignal.timeout(12000),
  });
  if (response.status === 409 || response.status === 401) conflict = true;
  if (!response.ok) throw new Error("Save unavailable");
  return (await response.json()).revision;
}

export async function flush() {
  clearTimeout(timer);
  timer = null;
  if (pending) return pending;
  if (!profile?.dirty || conflict) return;
  const copy = structuredClone(profile);
  pending = upload(copy).then(revision => {
    if (!profile) return;
    profile.revision = revision;
    profile.dirty = JSON.stringify(profile.data) !== JSON.stringify(copy.data);
    cache();
  }).catch(() => {
    // Leave changes in the local queue until connectivity returns.
  }).finally(() => {
    pending = null;
    if (profile?.dirty && navigator.onLine) schedule();
    indicator();
  });
  return pending;
}

function indicator() {
  document.getElementById("account-button").textContent =
    conflict ? "Review saves" : profile?.dirty ? "Save pending" : "Account";
}

export function startCloud() {
  if (!profile) return;
  document.getElementById("guest").hidden = false;
  window.addEventListener("online", flush);
  window.addEventListener("pageshow", event => {
    if (event.persisted && localStorage.getItem(active) !== profile?.user) location.reload();
  });
  window.addEventListener("pagehide", flush);
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) flush();
  });
  window.addEventListener("storage", event => {
    if (event.key === active && event.newValue !== profile.user) location.reload();
  });
  check().catch(indicator);
}

async function check() {
  await flush();
  const response = await fetch("/api/save", { cache: "no-store", signal: AbortSignal.timeout(10000) });
  if (!response.ok) {
    if (response.status === 401) conflict = true;
    indicator();
    throw new Error("Cloud unavailable");
  }
  const remote = await response.json();
  if (profile) conflict = remote.user !== profile.user || remote.revision !== profile.revision;
  indicator();
  return remote;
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

function summary(data) {
  const game = JSON.parse(data["stardust-game"]);
  return game.mode === "tetris" ? "Tetris board" : `${game.mode || "4x4"}, score ${game.score}, ${game.moves ?? 0} moves`;
}

export async function choices(user, names, status) {
  const remote = await check();
  if (remote.user !== user || (profile && profile.user !== user)) {
    status.textContent = "Account changed. Return to guest play before linking another account.";
    return;
  }
  if (profile && !conflict) {
    status.textContent = profile.dirty ? "Saved on this device. Upload pending." : "Signed in. Cloud save up to date.";
    return;
  }
  const cached = profile || JSON.parse(localStorage.getItem(key(user)));

  const device = cached?.data || Object.fromEntries(names.flatMap(name => {
    const value = localStorage.getItem(name);
    return value === null ? [] : [[name, value]];
  }));
  if (!device["stardust-game"]) throw new Error("Storage required");
  const deviceButton = document.getElementById("use-device");
  const cloudButton = document.getElementById("use-cloud");
  status.textContent = "Choose a game and its settings. The higher score per board is kept. Guest progress stays separate. Tetris saves the board choice only.";
  deviceButton.textContent = (cached ? "Use device save · " : "Import guest game · ") + summary(device);
  cloudButton.hidden = !remote.data;
  if (remote.data) cloudButton.textContent = "Use cloud save · " + summary(remote.data);
  async function choose(source) {
    if (!confirm("Use this save on all linked devices? This replaces the other account save, including theme unlocks.")) return;
    deviceButton.disabled = cloudButton.disabled = true;
    try {
      const data = { ...source };
      for (const name of names.filter(n => n.startsWith("stardust-best"))) {
        data[name] = String(Math.max(Number(device[name]) || 0, Number(remote.data?.[name]) || 0));
      }
      data[statsKey] = JSON.stringify(mergeStats(device[statsKey], remote.data?.[statsKey]));
      const save = { user, data, revision: remote.revision };
      save.revision = await upload(save);
      localStorage.setItem(key(user), JSON.stringify(save));
      localStorage.setItem(active, user);
      location.reload();
    } catch {
      status.textContent = "Couldn’t link this save. Reopen Account to check for changes.";
    } finally {
      deviceButton.disabled = cloudButton.disabled = false;
    }
  }
  deviceButton.onclick = () => choose(device);
  cloudButton.onclick = () => choose(remote.data);
  document.getElementById("save-choices").hidden = false;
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

export function recordMoves(mode, moves, first, won, highest) {
  try {
    const idKey = "stardust-counter-" + (profile?.user || "guest");
    device ??= localStorage.getItem(idKey);
    if (!device) {
      device = Array.from(crypto.getRandomValues(new Uint8Array(16)),
        byte => byte.toString(16).padStart(2, "0")).join("");
      localStorage.setItem(idKey, device);
    }
    statistics ??= mergeStats(getItem(statsKey));
    const row = statistics[device + ":" + mode] ??= { games: 0, moves: 0, wins: 0, highest: 0 };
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

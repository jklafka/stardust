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

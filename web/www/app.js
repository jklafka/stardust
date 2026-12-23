// Connects the page to the game compiled from Rust. `web/src/lib.rs` is the
// other side of this interface, so change the two together.

const cloud = await import("./cloud.js" + new URL(import.meta.url).search);

const SLIDE_MS = 200; // Keep in step with --slide-ms in style.css.
const SWIPE_MIN_PX = 24;
const HELP_LINGER_MS = 200; // Time for the pointer to cross from "?" to its popover.
const BEST_KEY = "stardust-best"; // The first mode's. Other modes add their id.
const GAME_KEY = "stardust-game";
const THEME_KEY = "stardust-theme";
const COLORS_KEY = "stardust-colors"; // Also read by the script in index.html's head.
const DEFAULT_THEME = "scale"; // The first theme in core's THEMES.
const TOP_TILES = "top-tiles"; // The file with every theme's top tile, for the theme tree.
const THEME_FILE_TIMEOUT_MS = 30000;
const THEME_FILE_RETRY_MS = 5000; // At least this long between tries while playing.
const SOUND_KEY = "stardust-sound"; // "off" when muted. Sound is on by default.
// Page color schemes. style.css defines each one, and web/src/colors.rs checks
// their contrast. Auto follows the device: Stardust Night or Catppuccin Latte.
const COLOR_SCHEMES = [
  { id: "auto", name: "Auto" },
  { id: "night", name: "Stardust Night" },
  { id: "dracula", name: "Dracula" },
  { id: "gruvbox", name: "Gruvbox Dark" },
  { id: "mocha", name: "Catppuccin Mocha" },
  { id: "latte", name: "Catppuccin Latte" },
];
// Version 2 added the move count, and version 3 the mode and blocked cells.
// Older saves still load, as games on the first mode.
// A Tetris game isn't saved mid-play: the save only records that Tetris was
// the mode, as { v: 3, mode: "tetris" }, so a reload returns to it.
const GAME_VERSION = 3;
const TETRIS_ID = "tetris"; // tetris::ID in core.
const DIRECTIONS = {
  ArrowUp: 0, ArrowDown: 1, ArrowLeft: 2, ArrowRight: 3,
  w: 0, W: 0, i: 0, I: 0,
  s: 1, S: 1, k: 1, K: 1,
  a: 2, A: 2, j: 2, J: 2,
  d: 3, D: 3, l: 3, L: 3,
};

const byId = (id) => document.getElementById(id);
const board = byId("board");
const tilesLayer = byId("tiles");
const overlay = byId("overlay");
const keepGoing = byId("keep-going");
const playAgain = byId("play-again");
const themeButton = byId("theme-button");
const themeDialog = byId("theme-dialog");
const themeTree = byId("theme-tree");
const colorsButton = byId("colors-button");
const boardButton = byId("board-button");
const colorsDialog = byId("colors-dialog");
const unlockDialog = byId("unlock-dialog");
const lightDevice = matchMedia("(prefers-color-scheme: light)");
const helpTip = byId("help-tip");
const helpButton = byId("help-button");
const coarsePointer = matchMedia("(pointer: coarse)");
// Phones, upright or on their side. Keep in step with the same query in style.css.
const phone = matchMedia("(pointer: coarse) and (max-width: 599px), (pointer: coarse) and (max-height: 499px)");
const settingsButton = byId("settings-button");
const settingsDialog = byId("settings-dialog");
const infoDialog = byId("info-dialog");
const tierFact = byId("tier-fact"); // Held here, because on phones it moves within the tier list.
const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");

let game;
let modes = [];
let themes = [];
let tree = []; // The theme tree's nodes, in the order of TREE in core/src/tree.rs.
let retired = []; // Themes that left the tree, as { id, cost }, in the order of RETIRED there.
let currentTheme = 0;
let settleTimer = null;
let pendingEffects = null;
let overlayKind = null;
let currentColors = "auto";
let soundOn = true;
let audio = null; // The AudioContext, made on the first sound.
let swipeEnded = false; // The last touch was a swipe, so the click that follows it isn't a tap.
let highestTier = 0; // The highest rank on the board, 0 before the game starts.
let chosenTier = null; // A tier index the player picked to read about, or null to follow the highest.
let tetris = null; // Tetris's drawing and input. See tetris.js.
let trackpad = null; // Reads two-finger swipes. See trackpad.js.
let lastLevel = 0; // Tetris's level when the page last caught up, to announce new ones.

const themeFiles = new Map(); // Requests for theme files, running or done, by file name.
const themeFilesUsed = new Set(); // Names of the files being waited for or already in `themes`.
const themeFilesFailed = new Map(); // When each file last failed, by name.

const isTetris = () => modes[game.stardust_mode()].tetris;

// Each mode keeps its own best score. The first mode's key predates modes.
const bestKey = (mode) => (mode === 0 ? BEST_KEY : `${BEST_KEY}-${modes[mode].id}`);

function loadBest(mode) {
  try {
    return Number.parseInt(cloud.getItem(bestKey(mode)), 10) || 0;
  } catch {
    return 0; // Storage can be blocked; the game still works without it.
  }
}

function saveBest(best) {
  try {
    cloud.setItem(bestKey(game.stardust_mode()), String(best));
  } catch {
    // A lost best score should never interrupt the game.
  }
}

// Every cell of the current board, row by row.
function boardCells() {
  const size = game.stardust_size();
  return Array.from({ length: size * size }, (_, i) => [Math.floor(i / size), i % size]);
}

// Pass played = false when the player didn't cause it, so that a fresh board
// never replaces a real game from another device.
function saveGame(played = true) {
  try {
    if (isTetris()) {
      cloud.setItem(GAME_KEY, JSON.stringify({ v: GAME_VERSION, mode: TETRIS_ID }), played);
      return;
    }
    const cells = boardCells();
    cloud.setItem(
      GAME_KEY,
      JSON.stringify({
        v: GAME_VERSION,
        mode: modes[game.stardust_mode()].id,
        board: cells.map(([r, c]) => game.stardust_cell(r, c)),
        blocked: cells.flatMap(([r, c], index) => (game.stardust_blocked(r, c) ? [index] : [])),
        score: game.stardust_score(),
        won: game.stardust_won() === 1,
        continued: game.stardust_continued() === 1,
        moves: game.stardust_moves(),
      }),
      played,
    );
  } catch {
    // A game that isn't saved should never interrupt play.
  }
}

// Restores the saved game if it is valid. Returns whether it did. Ranges of
// the board cells are checked in Rust; this only checks the shape and types.
function restoreGame() {
  try {
    const saved = JSON.parse(cloud.getItem(GAME_KEY));
    if (!saved || ![1, 2, GAME_VERSION].includes(saved.v)) return false;
    if (saved.v === 3 && saved.mode === TETRIS_ID) {
      const mode = modes.findIndex((m) => m.tetris);
      return game.stardust_set_mode(mode, loadBest(mode)) === 1;
    }
    const { board: cells, score, won, continued } = saved;
    const mode = saved.v < 3 ? 0 : modes.findIndex((m) => m.id === saved.mode);
    const blocked = saved.v < 3 ? [] : saved.blocked;
    if (mode < 0 || !Array.isArray(blocked)) return false;
    const { size } = modes[mode];
    if (!Array.isArray(cells) || cells.length !== size * size) return false;
    if (!cells.every((rank) => Number.isInteger(rank) && rank >= 0)) return false;
    if (!blocked.every((index) => Number.isInteger(index) && index >= 0)) return false;
    if (!Number.isInteger(score) || score < 0 || score > 0xffffffff) return false;
    if (typeof won !== "boolean" || typeof continued !== "boolean") return false;
    // Restoring loads onto the current mode, which must be the saved one.
    if (game.stardust_set_mode(mode, loadBest(mode)) !== 1) return false;
    game.stardust_restore_begin();
    cells.forEach((rank, index) => {
      if (blocked.includes(index)) game.stardust_restore_block(index);
      else game.stardust_restore_cell(index, rank);
    });
    // Version 1 didn't count moves. A game with a score had moves; one without
    // is treated as untouched.
    let moves;
    if (saved.v === 1) {
      moves = score === 0 ? 0 : 1;
    } else {
      moves = saved.moves;
      if (!Number.isInteger(moves) || moves < 0 || moves > 0xffffffff) return false;
    }
    return game.stardust_restore_commit(score, won ? 1 : 0, continued ? 1 : 0, moves) === 1;
  } catch {
    return false;
  }
}

function loadTheme() {
  try {
    const id = cloud.getItem(THEME_KEY);
    const index = themes.findIndex((theme) => theme.id === id);
    return index < 0 ? 0 : index;
  } catch {
    return 0;
  }
}

// The saved theme's file, asked for before the game has loaded, so the two
// download together. A wrong guess, such as a locked theme, only wastes it.
function requestSavedTheme() {
  let id = null;
  try {
    id = cloud.getItem(THEME_KEY);
  } catch {
    // Blocked storage means the default theme.
  }
  requestThemeFile(/^[a-z0-9-]+$/.test(id ?? "") ? id : DEFAULT_THEME);
}

function saveTheme() {
  try {
    cloud.setItem(THEME_KEY, themes[currentTheme].id);
  } catch {
    // A forgotten theme should never interrupt the game.
  }
}

// Loads the theme tree's unlocks and stardust. A missing or invalid save
// leaves a new player's state: only the root unlocked and no stardust. cloud.js
// works out the balance, including the refund for a retired theme.
function loadUnlocks() {
  try {
    const { dust, unlocked } = cloud.loadUnlocks();
    game.stardust_unlocks_begin(dust);
    for (const id of unlocked) {
      const node = tree.findIndex((n) => themes[n.theme].id === id);
      if (node >= 0) game.stardust_unlocks_restore(node);
    }
  } catch {
    // Blocked storage or a broken save means a fresh start.
  }
}

// Saves the unlocks, with any stardust just earned. The balance can come back
// lower than the game's, while two devices' double spending is worked off.
function saveUnlocks(earned = 0) {
  try {
    const unlocked = tree.flatMap((node, i) => (game.stardust_node_unlocked(i) ? [themes[node.theme].id] : []));
    if (cloud.saveUnlocks(earned, unlocked) !== game.stardust_dust()) loadUnlocks();
  } catch {
    // Lost unlocks should never interrupt the game.
  }
}

function readText(memory, ptr, len) {
  return new TextDecoder().decode(new Uint8Array(memory.buffer, ptr, len));
}

function readModes(memory) {
  const text = (ptr, len) => readText(memory, ptr, len);
  return Array.from({ length: game.stardust_mode_count() }, (_, mode) => {
    const rules = game.stardust_mode_rules(mode);
    const id = text(game.stardust_mode_id_ptr(mode), game.stardust_mode_id_len(mode));
    return {
      id,
      tetris: id === TETRIS_ID,
      name: text(game.stardust_mode_name_ptr(mode), game.stardust_mode_name_len(mode)),
      size: rules & 255,
      blocked: (rules >> 8) & 255,
      spawns: (rules >> 16) & 255,
      topRank: (rules >> 24) & 255,
    };
  });
}

// Every theme, drawn with glyphs and with no facts until its file arrives. See
// needThemeFile.
function readThemes(memory) {
  const text = (ptr, len) => readText(memory, ptr, len);
  return Array.from({ length: game.stardust_theme_count() }, (_, theme) => {
    const tiers = Array.from({ length: game.stardust_tier_count(theme) }, (_, tier) => ({
      key: `${theme}:${tier}`, // Marks its pictures on the page, so they can be replaced.
      glyph: String.fromCodePoint(game.stardust_tier_glyph(theme, tier)),
      sprite: null,
      label: null,
      fact: "",
      // The short name fits the smallest tiles. Everything here shows the
      // full name, and tiles fall back to the short one when it's too wide.
      name: text(
        game.stardust_tier_name_ptr(theme, tier),
        game.stardust_tier_name_len(theme, tier),
      ),
      fullName: text(
        game.stardust_tier_full_name_ptr(theme, tier),
        game.stardust_tier_full_name_len(theme, tier),
      ),
    }));
    return {
      id: text(game.stardust_theme_id_ptr(theme), game.stardust_theme_id_len(theme)),
      name: text(game.stardust_theme_name_ptr(theme), game.stardust_theme_name_len(theme)),
      win: text(game.stardust_theme_win_ptr(theme), game.stardust_theme_win_len(theme)),
      tiers,
      // The top tile again, for the theme's own picture. It can arrive before
      // the rest, and the tiles shouldn't mix a sprite with glyphs.
      top: { ...tiers[tiers.length - 1], key: `${theme}:top` },
    };
  });
}

// The theme tree: each node's theme, cost, requirements, place and branch.
function readTree(memory) {
  return Array.from({ length: game.stardust_node_count() }, (_, node) => {
    const place = game.stardust_node_place(node);
    return {
      theme: game.stardust_node_theme(node),
      cost: game.stardust_node_cost(node),
      requires: Array.from(
        { length: game.stardust_node_requirement_count(node) },
        (_, i) => game.stardust_node_requirement(node, i),
      ),
      column: place & 255,
      row: (place >> 8) & 255,
      branch: readText(memory, game.stardust_node_branch_ptr(node), game.stardust_node_branch_len(node)),
    };
  });
}

// Themes that left the tree. What they cost is refunded.
function readRetired(memory) {
  return Array.from({ length: game.stardust_retired_count() }, (_, i) => ({
    id: readText(memory, game.stardust_retired_id_ptr(i), game.stardust_retired_id_len(i)),
    cost: game.stardust_retired_cost(i),
  }));
}

// Fetches one of the files web/src/themes.rs writes. The only place that knows
// where they come from. An unknown path gets 404.html with status 404, and
// anything else that isn't JSON fails to parse, so both count as failures.
async function fetchThemeFile(name) {
  const release = new URL(import.meta.url).search;
  const response = await fetch(new URL(`themes/${name}.json${release}`, import.meta.url), {
    signal: AbortSignal.timeout(THEME_FILE_TIMEOUT_MS),
  });
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  return response.json();
}

// Starts a request, or shares the one for the same file. Failed ones are forgotten.
function requestThemeFile(name) {
  if (!themeFiles.has(name)) {
    const request = fetchThemeFile(name);
    request.catch(() => themeFiles.delete(name));
    themeFiles.set(name, request);
  }
  return themeFiles.get(name);
}

// Loads a file into `themes` unless that's done or under way, then updates the
// page. Play never waits for it: glyphs stand in, and a failure keeps them
// until the file is next needed.
async function needThemeFile(name, read) {
  if (themeFilesUsed.has(name)) return;
  themeFilesUsed.add(name);
  try {
    read(await requestThemeFile(name));
  } catch (error) {
    console.warn(`Couldn't load the theme file ${name}.`, error);
    themeFiles.delete(name); // It may have arrived but be malformed.
    themeFilesUsed.delete(name);
    themeFilesFailed.set(name, performance.now());
    return;
  }
  refreshPictures();
  if (name !== themes[currentTheme].id) return; // The player has moved on to another theme.
  renderFact();
  tetris.refresh();
}

// Loads the current theme's facts and pictures. This runs after every move, so
// it waits a little before trying a failed file again.
function needCurrentTheme() {
  const theme = themes[currentTheme];
  if (performance.now() - themeFilesFailed.get(theme.id) < THEME_FILE_RETRY_MS) return;
  needThemeFile(theme.id, (file) => readThemeFile(theme, file));
}

// Puts a theme's file into its tiers: all of it, or nothing if it's malformed.
function readThemeFile(theme, { tiers }) {
  if (tiers.length !== theme.tiers.length) throw new Error("wrong number of tiers");
  const read = tiers.map((tier, i) => {
    if (typeof tier.fact !== "string") throw new Error("no fact");
    return { ...readPicture(theme.tiers[i], tier), fact: tier.fact };
  });
  read.forEach((tier, i) => Object.assign(theme.tiers[i], tier));
  const { sprite, label } = read[read.length - 1];
  Object.assign(theme.top, { sprite, label });
}

// Puts every theme's top tile into `themes`, skipping any that doesn't match.
function readTopTiles(file) {
  for (const theme of themes) {
    try {
      Object.assign(theme.top, readPicture(theme.top, file[theme.id]));
    } catch {
      // Its glyph, or the sprite from its own file, stays.
    }
  }
}

// A tier's sprite and label from a file. A page left open since an older
// release gets newer files, so the names must match the tiers it knows.
function readPicture(tier, { name, sprite, label }) {
  if (name !== tier.name) throw new Error(`${name} isn't ${tier.name}`);
  if (label !== undefined && typeof label !== "string") throw new Error("not a label");
  return { sprite: sprite ? readSprite(sprite) : null, label: label ?? null };
}

// A sprite as image data. Characters that aren't in its palette are transparent.
function readSprite({ palette, rows }) {
  const width = rows[0].length;
  if (!rows.every((row) => typeof row === "string" && row.length === width)) throw new Error("not a sprite");
  const image = new ImageData(width, rows.length);
  const pixels = new DataView(image.data.buffer);
  [...rows.join("")].forEach((char, i) => {
    if (Object.hasOwn(palette, char)) pixels.setUint32(i * 4, Number.parseInt(`${palette[char]}ff`, 16));
  });
  return image;
}

// Swaps the glyphs on the page for sprites or labels that have arrived since.
// Only the pictures change, in place, so a sliding tile keeps sliding and a
// focused button keeps its focus.
function refreshPictures() {
  for (const old of document.querySelectorAll(".glyph[data-picture]")) {
    const [theme, index] = old.dataset.picture.split(":");
    const tier = index === "top" ? themes[theme].top : themes[theme].tiers[index];
    if (!tier.sprite && !tier.label) continue;
    const picture = createPicture(tier);
    if (old.hasAttribute("aria-hidden")) picture.setAttribute("aria-hidden", "true");
    old.replaceWith(picture);
  }
}

// A canvas rather than an image: tiles are redrawn after every move, and a canvas
// shows its pixels at once where a new image can flicker while it decodes.
function createSprite(image) {
  const canvas = document.createElement("canvas");
  canvas.className = "sprite";
  canvas.width = image.width;
  canvas.height = image.height;
  canvas.setAttribute("aria-hidden", "true");
  canvas.getContext("2d")?.putImageData(image, 0, 0);
  return canvas;
}

function createPart(className, text) {
  const part = document.createElement("span");
  part.className = className;
  part.textContent = text;
  return part;
}

// A short text label, such as "/p/". Marks around the symbol, such as slashes
// and brackets, get their own spans so the page can style them apart.
// Its length in characters sets --chars, so longer labels can shrink to fit.
function createLabel(text) {
  const label = document.createElement("span");
  label.className = "label";
  label.style.setProperty("--chars", [...text].length);
  for (const char of text) {
    label.append("/[]⟨⟩".includes(char) ? createPart("label-mark", char) : char);
  }
  return label;
}

// A tier's picture: its sprite, its label or its glyph, whichever it has.
function createPicture(tier) {
  if (tier.sprite) return createSprite(tier.sprite);
  if (tier.label) return createLabel(tier.label);
  const glyph = createPart("glyph", tier.glyph);
  glyph.dataset.picture = tier.key; // So refreshPictures can replace it.
  return glyph;
}

// The tiers the current board uses, lowest first: a theme's 12, or 11 on a
// board that skips the theme's extra tier. Index + 1 is the rank. A theme that
// doesn't fit the board shows all of its own tiers.
function ladder(theme = currentTheme) {
  if (!themeFits(theme)) return themes[theme].tiers;
  const top = modes[game.stardust_mode()].topRank;
  return Array.from({ length: top }, (_, i) => themes[theme].tiers[game.stardust_tier_index(theme, i + 1)]);
}

// Themes with 11 tiers fit only boards with 11, such as 4×4.
const themeFits = (theme, mode = game.stardust_mode()) => game.stardust_theme_fits(theme, mode) === 1;

// The names of the boards a theme can be played on.
const fittingBoards = (theme) => modes.filter((_, mode) => themeFits(theme, mode)).map((mode) => mode.name);

// Where a theme can be played, such as "4×4 only", or "" if it fits this board.
function fitNote(theme) {
  if (themeFits(theme)) return "";
  return `${fittingBoards(theme).join(", ")} only`;
}

// Follows the game's theme, which falls back to the default when the board
// changes to one the theme doesn't fit.
function syncTheme() {
  const index = game.stardust_theme();
  if (index === currentTheme) return;
  currentTheme = index;
  saveTheme();
}

function createTile(rank, r, c, effect) {
  const index = game.stardust_tier_index(currentTheme, rank);
  const tier = themes[currentTheme].tiers[index];
  const tile = document.createElement("div");
  tile.className = effect ? `tile ${effect}` : "tile";
  // Colors belong to a theme's tiers, so they follow the tier, not the rank.
  tile.style.setProperty("--tile", `var(--tile-${index + 1})`);
  tile.style.setProperty("--ink", `var(--ink-${index + 1})`);
  placeTile(tile, r, c);

  const name = createPart("name", tier.fullName);
  if (tier.fullName !== tier.name) {
    name.dataset.full = tier.fullName;
    name.dataset.short = tier.name;
  }
  tile.append(createPart("rank", rank), createPicture(tier), name);
  return tile;
}

// Tiles show a tier's full name, such as Schopenhauer, unless it's wider than
// the tile, which then shows the short name, such as Schopen. All names are
// reset before any is measured, so the page lays out only once.
function fitTileNames() {
  const names = [...tilesLayer.querySelectorAll(".name[data-short]")];
  names.forEach((name) => (name.textContent = name.dataset.full));
  const tooWide = names.filter((name) => name.scrollWidth > name.clientWidth);
  tooWide.forEach((name) => (name.textContent = name.dataset.short));
}

// A resized board has room for more or less of each name.
new ResizeObserver(fitTileNames).observe(tilesLayer);

function placeTile(tile, r, c) {
  tile.style.setProperty("--r", r);
  tile.style.setProperty("--c", c);
  tile.dataset.cell = `${r},${c}`;
}

function cellKey(packed) {
  return `${packed & 15},${(packed >> 4) & 15}`;
}

// Draws the empty cells behind the tiles, with blocked ones shaded. The
// board's size can change between games, so tiles size themselves from --size.
function renderCells() {
  board.classList.toggle("tetris", isTetris());
  renderHelp();
  if (isTetris()) {
    lastLevel = game.stardust_tetris_level();
    tetris.activate();
    return;
  }
  tetris.deactivate();
  board.style.setProperty("--size", game.stardust_size());
  board.dataset.size = game.stardust_size();
  document.querySelector(".cells").replaceChildren(
    ...boardCells().map(([r, c]) => {
      const cell = document.createElement("div");
      if (game.stardust_blocked(r, c)) cell.className = "blocked";
      return cell;
    }),
  );
}

// Draws the board at rest, with spawn fades from the move that just ended.
function renderTiles(effects) {
  if (isTetris()) {
    tilesLayer.replaceChildren();
    tetris.draw();
    return;
  }
  const tiles = [];
  for (const [r, c] of boardCells()) {
    const rank = game.stardust_cell(r, c);
    if (rank) {
      const effect = effects?.spawned.has(`${r},${c}`) ? "spawn" : null;
      tiles.push(createTile(rank, r, c, effect));
    }
  }
  tilesLayer.replaceChildren(...tiles);
  fitTileNames();
}

function renderStats() {
  byId("score").textContent = game.stardust_score();
  byId("best").textContent = game.stardust_best();

  // In Tetris, each level is a step up the tiers.
  let highest = 0;
  if (isTetris()) highest = game.stardust_tetris_level_tier(game.stardust_tetris_level()) + 1;
  else for (const [r, c] of boardCells()) highest = Math.max(highest, game.stardust_cell(r, c));
  tierButtons().forEach((button, index) => {
    button.classList.toggle("reached", index < highest);
    button.classList.toggle("highest", index + 1 === highest);
  });
  // A new highest tier shows its fact, even over one the player picked.
  if (highest !== highestTier) {
    highestTier = highest;
    chosenTier = null;
  }
  renderFact();
}

const tierButtons = () => [...byId("tier-list").querySelectorAll(".tier")];

// Shows the fact for the tier the player picked, or else for the highest one.
function renderFact() {
  const index = chosenTier ?? Math.max(highestTier, 1) - 1;
  const tier = ladder()[index];
  tierFact.hidden = !tier.fact;
  tierFact.replaceChildren(createPart("tier-fact-name", tier.fullName), ` ${tier.fact}`);
  tierButtons().forEach((button, i) => button.setAttribute("aria-pressed", String(i === chosenTier)));
  // On phones the fact opens under its tier, so it's in view after a tap.
  if (phone.matches) tierButtons()[index].after(tierFact);
}

function renderOverlay() {
  const paused = isTetris() && game.stardust_tetris_paused() === 1;
  const kind = game.stardust_showing_win() ? "win" : game.stardust_over() ? "over" : paused ? "paused" : null;
  if (kind === overlayKind) return;
  const hadFocus = overlay.contains(document.activeElement);
  overlayKind = kind;
  overlay.hidden = !kind;
  overlay.dataset.kind = kind ?? "";
  board.classList.toggle("game-over", kind === "over");
  if (!kind) {
    if (hadFocus) board.focus();
    return;
  }

  writeOverlay();
  keepGoing.hidden = kind === "over";
  keepGoing.textContent = kind === "paused" ? "Resume" : "Keep going";
  (kind === "over" ? playAgain : keepGoing).focus();
}

// Fills in the overlay text, which depends on the theme.
function writeOverlay() {
  const score = game.stardust_score();
  const ending = isTetris() ? "The well is full" : "No moves left";
  const title = { win: themes[currentTheme].win, over: ending, paused: "Paused" }[overlayKind];
  byId("overlay-title").textContent = title;
  byId("overlay-score").textContent =
    overlayKind === "over" ? `Score ${score} · Best ${game.stardust_best()}` : `Score ${score}`;
  byId("status").textContent = `${title} Score ${score}.`;
}

function renderTierList() {
  chosenTier = null;
  byId("tier-list").replaceChildren(
    ...ladder().map((tier, index) => {
      const item = document.createElement("li");
      const button = document.createElement("button");
      button.type = "button";
      button.className = "tier";
      button.addEventListener("click", () => {
        // A swipe that starts on a tier moves the tiles, but the browser
        // still sends the tier a click when the finger lifts.
        if (swipeEnded) return;
        chosenTier = index;
        needCurrentTheme(); // If its facts failed to load, try again.
        const top = button.getBoundingClientRect().top;
        renderFact();
        // On phones, closing a fact above would move the tier from under the finger.
        if (infoDialog.open) {
          button.closest(".sheet-body").scrollTop += button.getBoundingClientRect().top - top;
          tierFact.scrollIntoView({ block: "nearest" });
        }
      });
      const number = document.createElement("span");
      number.className = "number";
      number.textContent = index + 1;
      const picture = createPicture(tier);
      picture.setAttribute("aria-hidden", "true"); // The name says it in words.
      button.append(number, picture, createPart("tier-name", tier.fullName));
      item.append(button);
      return item;
    }),
  );
}

// A theme's picture: its top tile, as a sprite, a label or a glyph.
function themePicture(theme) {
  return createPicture(theme.top);
}

// A mode's rules in words, such as "5×5: 1 blocked cell, 2 new tiles per move, 12 tiers".
function describeMode(index) {
  const mode = modes[index];
  if (mode.tetris) return `${mode.name}: clear rows to climb a tier every 10 lines, ${mode.topRank} tiers`;
  const count = (n, word) => `${n} ${word}${n === 1 ? "" : "s"}`;
  const rules = [`${count(mode.spawns, "new tile")} per move`, count(mode.topRank, "tier")];
  if (mode.blocked) rules.unshift(count(mode.blocked, "blocked cell"));
  return `${mode.name}: ${rules.join(", ")}`;
}

// Shows which board is current and whether it can be changed now, which is
// when the theme can.
function renderBoardControl() {
  const allowed = game.stardust_can_switch_mode() === 1;
  const mode = game.stardust_mode();
  boardButton.textContent = modes[mode].name;
  boardButton.title = describeMode(mode);
  byId("board-rules").textContent = describeMode(mode);
  boardButton.disabled = !allowed;
  boardButton.setAttribute("aria-describedby", allowed ? "board-rules" : "board-rules theme-note");
}

// Shows which theme is current, the stardust to spend, and whether the theme
// can be changed now. The button always opens the theme tree, so players can
// look at it mid-game, and the note says when themes can be chosen and
// unlocked.
function renderThemeControl() {
  const allowed = game.stardust_can_switch_theme() === 1;
  const theme = themes[currentTheme];
  needCurrentTheme();
  document.documentElement.dataset.theme = theme.id;
  if (themeButton.dataset.theme !== theme.id) {
    themeButton.dataset.theme = theme.id;
    byId("theme-button-picture").dataset.theme = theme.id;
    byId("theme-button-picture").replaceChildren(themePicture(theme));
    byId("theme-button-name").textContent = theme.name;
    byId("info-title").textContent = theme.name;
    tetris.refresh(); // Its blocks take the theme's colors and pictures.
  }
  byId("dust-count").textContent = game.stardust_dust();
  if (allowed) themeButton.removeAttribute("aria-describedby");
  else themeButton.setAttribute("aria-describedby", "theme-note");
  byId("theme-note").hidden = allowed;
  renderBoardControl();
  renderPauseButton();
}

// Builds the theme tree: one button per node, placed on a grid by its column
// (steps from the root) and row, with a label above the first row of each
// branch. Lines between nodes are drawn later, once the buttons have sizes.
function buildThemeTree() {
  const rows = Math.max(...tree.map((node) => node.row)) + 1;
  const gridRows = [];
  let branch = null;
  let gridRow = 1;
  for (let row = 0; row < rows; row += 1) {
    const first = tree
      .filter((node) => node.row === row)
      .reduce((a, b) => (b.column < a.column ? b : a));
    if (first.branch !== branch) {
      branch = first.branch;
      const label = createPart("tree-branch", branch);
      label.setAttribute("aria-hidden", "true"); // Each node's label names its branch.
      label.style.gridRow = gridRow;
      themeTree.append(label);
      gridRow += 1;
    }
    gridRows[row] = gridRow;
    gridRow += 1;
  }
  themeTree.style.setProperty("--columns", Math.max(...tree.map((node) => node.column)) + 1);
  themeTree.append(
    ...tree.map((node, index) => {
      const theme = themes[node.theme];
      const button = document.createElement("button");
      button.type = "button";
      button.className = "tree-node";
      button.dataset.index = index;
      button.style.gridColumn = node.column + 1;
      button.style.gridRow = gridRows[node.row];
      const picture = document.createElement("span");
      picture.className = "theme-picture";
      picture.dataset.theme = theme.id;
      picture.setAttribute("aria-hidden", "true");
      picture.append(themePicture(theme));
      const status = createPart("tree-node-status", "");
      status.setAttribute("aria-hidden", "true");
      const fit = createPart("tree-node-fit", "");
      fit.setAttribute("aria-hidden", "true");
      button.append(picture, createPart("tree-node-name", theme.name), status, fit);
      button.addEventListener("click", () => pressNode(index));
      button.addEventListener("focus", () => showNodeDetail(index));
      button.addEventListener("pointerenter", () => showNodeDetail(index));
      return button;
    }),
  );
  new ResizeObserver(drawTreeLines).observe(themeTree);
}

const nodeButtons = () => [...themeTree.querySelectorAll(".tree-node")];

// A node's state: unlocked, affordable (can be unlocked now), waiting
// (affordable, but the game allows unlocking only when it ends) or locked.
function nodeState(index) {
  if (game.stardust_node_unlocked(index)) return "unlocked";
  const affordable = game.stardust_node_available(index) && game.stardust_dust() >= tree[index].cost;
  if (!affordable) return "locked";
  return game.stardust_can_unlock() === 1 ? "affordable" : "waiting";
}

const WAITING_NOTE = "Unlock it when this game ends.";

// Why a locked node can't be unlocked yet, or null if it can.
function lockedReason(index) {
  const missing = tree[index].requires.find((p) => !game.stardust_node_unlocked(p));
  if (missing !== undefined) return `Unlock ${themes[tree[missing].theme].name} first.`;
  const short = tree[index].cost - game.stardust_dust();
  return short > 0 ? `Needs ${short} more stardust.` : null;
}

// A node in words, for its label and the line under the tree.
function describeNode(index) {
  const node = tree[index];
  const theme = themes[node.theme];
  const tiers = ladder(node.theme);
  const fit = fitNote(node.theme);
  const about = `${theme.name}, ${tiers[0].fullName} to ${tiers[tiers.length - 1].fullName}, ${node.branch}${fit ? `, ${fit}` : ""}.`;
  const state = nodeState(index);
  if (state === "unlocked") {
    if (node.theme === currentTheme) return `${about} In use.`;
    if (fit) return `${about} Unlocked, but it can't be played on this board.`;
    return game.stardust_can_switch_theme() === 1
      ? `${about} Unlocked. Press to use it.`
      : `${about} Unlocked. Themes can be changed before the first move or when the game ends.`;
  }
  if (state === "affordable") return `${about} Press to unlock it for ${node.cost} stardust.`;
  if (state === "waiting") return `${about} Costs ${node.cost} stardust, which you have. ${WAITING_NOTE}`;
  return `${about} Locked: costs ${node.cost} stardust. ${lockedReason(index)}`;
}

function showNodeDetail(index) {
  byId("tree-detail").textContent = describeNode(index);
}

// Shows each node's state and the stardust to spend.
function renderTree() {
  byId("tree-dust").textContent = game.stardust_dust();
  nodeButtons().forEach((button, index) => {
    const node = tree[index];
    const state = nodeState(index);
    const current = node.theme === currentTheme;
    button.dataset.state = state;
    // Locked and not fitting the board are separate: a theme can be both, and
    // can still be unlocked. An unlocked one that doesn't fit can't be used,
    // but stays focusable so the detail can say where it fits.
    const fit = fitNote(node.theme);
    if (fit && state === "unlocked") button.setAttribute("aria-disabled", "true");
    else button.removeAttribute("aria-disabled");
    button.querySelector(".tree-node-fit").textContent = fit;
    if (current) button.setAttribute("aria-current", "true");
    else button.removeAttribute("aria-current");
    const mark = { locked: "🔒", affordable: "✨", waiting: "⏳" }[state];
    button.querySelector(".tree-node-status").textContent =
      state === "unlocked" ? (current ? "✓ In use" : "✓ Unlocked") : `${mark} ${node.cost}`;
    button.setAttribute("aria-label", describeNode(index));
  });
  drawTreeLines();
}

// Draws a line from each node to every node it requires, from the right edge
// of one to the left edge of the other. Lines bend halfway across the gap
// before the later node, so branches share a trunk.
function drawTreeLines() {
  if (!themeDialog.open) return;
  const svg = themeTree.querySelector(".tree-lines");
  const buttons = nodeButtons();
  svg.setAttribute("width", themeTree.scrollWidth);
  svg.setAttribute("height", themeTree.scrollHeight);
  const gap = Number.parseFloat(getComputedStyle(themeTree).columnGap) || 0;
  const paths = tree.flatMap((node, index) =>
    node.requires.map((parent) => {
      const from = buttons[parent];
      const to = buttons[index];
      const x1 = from.offsetLeft + from.offsetWidth;
      const y1 = from.offsetTop + from.offsetHeight / 2;
      const x2 = to.offsetLeft;
      const y2 = to.offsetTop + to.offsetHeight / 2;
      const bend = x2 - gap / 2;
      const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
      path.setAttribute("d", `M${x1} ${y1}H${bend}V${y2}H${x2}`);
      const state = game.stardust_node_unlocked(index)
        ? "unlocked"
        : game.stardust_node_unlocked(parent) ? "open" : "locked";
      path.setAttribute("class", state);
      return path;
    }),
  );
  // Lines into unlocked nodes go last, so they're drawn over the others.
  const order = { locked: 0, open: 1, unlocked: 2 };
  paths.sort((a, b) => order[a.getAttribute("class")] - order[b.getAttribute("class")]);
  svg.replaceChildren(...paths);
}

function openThemeTree() {
  if (themeDialog.open) return;
  // The tree opens mid-game too, so a falling Tetris piece pauses behind it.
  if (isTetris()) game.stardust_tetris_set_paused(1);
  settle(); // Nothing should be moving behind the dialog.
  needThemeFile(TOP_TILES, readTopTiles);
  themeDialog.showModal();
  renderTree();
  const current = tree.findIndex((node) => node.theme === currentTheme);
  const button = nodeButtons()[Math.max(current, 0)];
  button.focus();
  button.scrollIntoView({ block: "nearest", inline: "nearest" });
  showNodeDetail(Math.max(current, 0));
}

// Unlocks a node the player can afford, or uses an unlocked node's theme if
// the game allows it now. Otherwise says why not.
function pressNode(index) {
  const node = tree[index];
  const name = themes[node.theme].name;
  const say = (text) => {
    byId("tree-detail").textContent = text;
    byId("tree-status").textContent = text;
  };
  const state = nodeState(index);
  if (state === "unlocked") {
    if (node.theme === currentTheme) {
      themeDialog.close();
    } else if (!themeFits(node.theme)) {
      say(`${name} doesn't fit this board: ${fitNote(node.theme)}.`);
    } else if (game.stardust_can_switch_theme() === 1) {
      chooseTheme(node.theme);
      themeDialog.close();
    } else {
      say(`${name} is unlocked. Themes can be changed before the first move or when the game ends.`);
    }
  } else if (state === "affordable" && game.stardust_unlock(index) === 1) {
    playChime(); // First, while the press still counts as a user gesture.
    saveUnlocks();
    renderTree();
    renderThemeControl();
    say(`Unlocked ${name} for ${node.cost} stardust.`);
    celebrateUnlock(index);
  } else if (state === "waiting") {
    say(`${name} costs ${node.cost} stardust, which you have. ${WAITING_NOTE} Themes unlock before the first move, after a win, or when the game is over.`);
  } else {
    say(`${name} is locked. ${lockedReason(index)}`);
  }
}

// Arrow keys move to the nearest node in that direction: across columns for
// Left and Right, and across rows for Up and Down.
function onTreeKeyDown(event) {
  const step = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[event.key];
  const focused = event.target.closest?.(".tree-node");
  if (!step || !focused) return;
  event.preventDefault();
  const from = tree[Number(focused.dataset.index)];
  const [dx, dy] = step;
  let best = null;
  let bestScore = Infinity;
  tree.forEach((node, index) => {
    const across = dx ? (node.column - from.column) * dx : (node.row - from.row) * dy;
    if (across <= 0) return;
    const aside = dx ? Math.abs(node.row - from.row) : Math.abs(node.column - from.column);
    const score = across * 2 + aside * 3;
    if (score < bestScore) {
      bestScore = score;
      best = index;
    }
  });
  if (best !== null) nodeButtons()[best].focus();
}

// Celebrates a node just unlocked: a dialog over the tree with the theme's
// picture, its branch and tiers, and an offer to switch to it. Motion stays
// calm: the dialog, a halo and a few sparkles only fade and drift.
function celebrateUnlock(index) {
  const node = tree[index];
  const theme = themes[node.theme];
  const tiers = ladder(node.theme);
  const fits = themeFits(node.theme);
  const picture = byId("unlock-picture");
  picture.dataset.theme = theme.id;
  picture.replaceChildren(themePicture(theme));
  byId("unlock-name").textContent = theme.name;
  byId("unlock-branch").textContent = `${node.branch} branch`;
  byId("unlock-tiers").textContent = `${tiers[0].fullName} to ${tiers[tiers.length - 1].fullName}`;
  const fitText = byId("unlock-fit");
  fitText.textContent = fits ? "" : `It doesn't fit this board. Play it on ${fittingBoards(node.theme).join(" or ")}.`;
  fitText.hidden = fits;
  const yes = byId("unlock-yes");
  yes.textContent = `Switch to ${theme.name}`;
  yes.hidden = !fits;
  byId("unlock-no").textContent = fits ? "Not now" : "OK";
  unlockDialog.dataset.node = index;
  needThemeFile(TOP_TILES, readTopTiles); // Does nothing if the tree already loaded it.
  scatterSparkles();
  unlockDialog.showModal();
  (fits ? yes : byId("unlock-no")).focus();
}

// A handful of sparkles that drift slowly up and fade, once. None when the
// player prefers less motion.
function scatterSparkles() {
  const field = byId("unlock-sparkles");
  if (reducedMotion.matches) {
    field.replaceChildren();
    return;
  }
  const count = 12;
  field.replaceChildren(
    ...Array.from({ length: count }, (_, i) => {
      const sparkle = createPart("unlock-sparkle", i % 3 === 0 ? "✦" : "·");
      // Spread across the width, a little random, rising from the lower half.
      sparkle.style.left = `${((i + 0.2 + Math.random() * 0.6) / count) * 100}%`;
      sparkle.style.top = `${45 + Math.random() * 45}%`;
      sparkle.style.animationDelay = `${Math.round(Math.random() * 900)}ms`;
      sparkle.style.animationDuration = `${2200 + Math.round(Math.random() * 1200)}ms`;
      return sparkle;
    }),
  );
}

// Closes the celebration. Yes switches to the theme and closes the tree too,
// and No returns to the tree. Escape and the backdrop mean No.
function finishUnlock(switchTo) {
  const index = Number(unlockDialog.dataset.node);
  unlockDialog.close();
  if (switchTo && themeFits(tree[index].theme)) {
    chooseTheme(tree[index].theme);
    themeDialog.close();
  }
}

function loadSound() {
  try {
    return localStorage.getItem(SOUND_KEY) !== "off";
  } catch {
    return true; // Blocked storage just means the default: sound on.
  }
}

function saveSound() {
  try {
    if (soundOn) localStorage.removeItem(SOUND_KEY);
    else localStorage.setItem(SOUND_KEY, "off");
  } catch {
    // A forgotten choice should never interrupt the game.
  }
}

// Sound switches sit in the Colors dialog and on the unlock celebration.
function renderSoundButtons() {
  for (const button of document.querySelectorAll(".sound-button")) {
    button.setAttribute("aria-pressed", String(soundOn));
    button.title = soundOn ? "Sound on" : "Sound off";
    button.classList.toggle("muted", !soundOn);
    const state = button.querySelector(".sound-state");
    if (state) state.textContent = soundOn ? "On" : "Off";
  }
}

function toggleSound() {
  soundOn = !soundOn;
  saveSound();
  renderSoundButtons();
  if (!soundOn) audio?.suspend().catch(() => {});
}

// Plays notes synthesized with the Web Audio API, unless sound is off. Each
// note is { freq, at, length, gain, type }: Hz, seconds from now, seconds to
// fade out, peak gain and oscillator type. Notes rise softly and decay
// slowly. Call it from a click or key press the first time, because browsers
// only start audio from a user gesture. Any failure is silent.
function playNotes(notes) {
  if (!soundOn) return;
  try {
    const AudioContext = window.AudioContext || window.webkitAudioContext;
    if (!AudioContext) return;
    audio ??= new AudioContext();
    if (audio.state === "suspended") audio.resume().catch(() => {});
    const start = audio.currentTime + 0.03;
    for (const { freq, at, length, gain, type = "sine" } of notes) {
      const begin = start + at;
      const oscillator = audio.createOscillator();
      oscillator.type = type;
      oscillator.frequency.value = freq;
      const envelope = audio.createGain();
      envelope.gain.setValueAtTime(0.0001, begin);
      envelope.gain.exponentialRampToValueAtTime(gain, begin + 0.04);
      envelope.gain.exponentialRampToValueAtTime(0.0001, begin + length);
      oscillator.connect(envelope).connect(audio.destination);
      oscillator.start(begin);
      oscillator.stop(begin + length + 0.05);
    }
  } catch {
    // Sound is a nicety. It should never interrupt the game.
  }
}

// A soft bell-like arpeggio up a major chord, C E G C, each note with a quiet
// octave above it. Together they peak around 0.15.
function playChime() {
  const chord = [523.25, 659.25, 783.99, 1046.5];
  playNotes(
    chord.flatMap((freq, i) => [
      { freq, at: i * 0.12, length: 2.2 + i * 0.3, gain: 0.05 },
      { freq: freq * 2, at: i * 0.12, length: 1.2, gain: 0.012 },
    ]),
  );
}

// Changes the theme if the game allows it. Redraws everything at once.
function chooseTheme(index) {
  if (index === currentTheme || game.stardust_set_theme(index) !== 1) return;
  settle(); // Finish any slide first, so nothing animates across the switch.
  currentTheme = index;
  saveTheme();
  themeFilesFailed.delete(themes[index].id); // Choosing a theme tries a failed file at once.
  renderTierList();
  renderTiles(null);
  renderStats();
  if (overlayKind) writeOverlay();
  renderThemeControl();
  settingsDialog.close(); // On phones, show the board in its new theme.
}

// Starts a new game on another board if the game allows it now. Each board
// has its own best score.
function chooseMode(index) {
  if (index === game.stardust_mode() || game.stardust_can_switch_mode() !== 1) return;
  settle(); // Finish any slide first, so nothing animates across the switch.
  if (game.stardust_set_mode(index, loadBest(index)) !== 1) return;
  lastLocks = 0;
  levelWon = false;
  pendingEffects = null;
  syncTheme();
  saveGame();
  renderCells();
  renderTierList();
  settle();
  byId("status").textContent = `New game. ${describeMode(index)}.`;
}

const nextMode = () => (game.stardust_mode() + 1) % modes.length;

// Finishes any running animation, so fast input never waits for one.
function settle() {
  if (settleTimer !== null) {
    clearTimeout(settleTimer);
    settleTimer = null;
  }
  renderTiles(pendingEffects);
  pendingEffects = null;
  renderStats();
  renderOverlay();
  renderThemeControl();
}

function move(direction) {
  closeHelp(); // It covers part of the board.
  // Tiles can only slide from a position the browser has already drawn. At rest they
  // have one. If a slide is running, finish it and make the browser register the result.
  if (settleTimer !== null) {
    settle();
    tilesLayer.getBoundingClientRect();
  }
  const bestBefore = game.stardust_best();
  const dustBefore = game.stardust_dust();
  const wonBefore = game.stardust_won();
  if (!game.stardust_try_move(direction)) return;
  const rank = Math.max(...boardCells().map(([r, c]) => game.stardust_cell(r, c)));
  cloud.recordMoves(modes[game.stardust_mode()].id, 1, game.stardust_moves() === 1,
    !wonBefore && game.stardust_won() === 1, rank);
  saveGame();
  if (game.stardust_best() !== bestBefore) saveBest(game.stardust_best());
  if (game.stardust_dust() !== dustBefore) {
    saveUnlocks(game.stardust_dust() - dustBefore);
    byId("dust-count").textContent = game.stardust_dust();
  }

  const resting = new Map(
    [...tilesLayer.children].map((tile) => [tile.dataset.cell, tile]),
  );
  for (let i = 0; i < game.stardust_slide_count(); i += 1) {
    const slide = game.stardust_slide(i);
    const tile = resting.get(`${slide & 15},${(slide >> 4) & 15}`);
    if (tile) placeTile(tile, (slide >> 8) & 15, (slide >> 12) & 15);
  }

  const spawned = new Set();
  for (let i = 0; i < game.stardust_spawn_count(); i += 1) spawned.add(cellKey(game.stardust_spawned(i)));
  pendingEffects = { spawned };

  byId("score").textContent = game.stardust_score();
  byId("best").textContent = game.stardust_best();

  if (reducedMotion.matches) {
    settle();
  } else {
    settleTimer = setTimeout(settle, SLIDE_MS);
  }
}

let lastLocks = 0;
let levelWon = false;

function newGame() {
  lastLocks = 0;
  levelWon = false;
  pendingEffects = null;
  game.stardust_new_game();
  saveGame();
  renderCells(); // Blocked cells move to new places.
  settle();
}

function continuePlaying() {
  if (overlayKind === "paused") {
    tetris.setPaused(false);
    settle();
    return;
  }
  game.stardust_continue();
  saveGame();
  settle();
  if (isTetris()) tetris.resume();
}

// Pausing is only for Tetris, where pieces fall on their own.
function togglePause() {
  if (!isTetris() || (overlayKind && overlayKind !== "paused")) return;
  tetris.setPaused(game.stardust_tetris_paused() === 0);
  settle();
}

function renderPauseButton() {
  const button = byId("pause-button");
  const playing = isTetris() && game.stardust_tetris_started() === 1 && game.stardust_over() === 0;
  const paused = game.stardust_tetris_paused() === 1;
  button.hidden = !playing;
  button.classList.toggle("paused", paused);
  button.setAttribute("aria-label", paused ? "Resume" : "Pause");
  button.title = paused ? "Resume" : "Pause";
}

// Catches the page up with a Tetris game that moved on its own.
function tetrisChanged() {
  const locks = game.stardust_tetris_locks();
  if (locks > lastLocks) {
    cloud.played();
    const won = game.stardust_won() === 1;
    cloud.recordMoves(TETRIS_ID, locks - lastLocks, lastLocks === 0,
      won && !levelWon, game.stardust_tetris_level());
    levelWon = won;
  }
  lastLocks = locks;
  if (game.stardust_best() > loadBest(game.stardust_mode())) saveBest(game.stardust_best());
  const level = game.stardust_tetris_level();
  if (level !== lastLevel) {
    lastLevel = level;
    const tier = ladder()[game.stardust_tetris_level_tier(level)];
    byId("status").textContent = `Level ${level}: ${tier.fullName}.`;
  }
  renderStats();
  renderOverlay();
  renderThemeControl();
}

function onKeyDown(event) {
  if (event.ctrlKey || event.metaKey || event.altKey) return;
  if (dialogOpen()) return; // Dialogs have their own keys, and the game waits behind them.
  if (event.key === "Escape" && helpOpen()) {
    closeHelp(); // Only that, so Escape doesn't also pause Tetris.
    return;
  }
  if (isTetris()) {
    if (event.key === "p" || event.key === "P" || event.key === "Escape") {
      togglePause();
      return;
    }
    if ((event.key === "c" || event.key === "C") && overlayKind === "win") {
      continuePlaying();
      return;
    }
    if (!overlayKind && tetris.keyDown(event)) {
      closeHelp();
      return;
    }
  }
  if (event.key in DIRECTIONS) {
    if (isTetris()) return;
    event.preventDefault();
    move(DIRECTIONS[event.key]);
  } else if (event.key === "n" || event.key === "N") {
    newGame();
  } else if (event.key === "t" || event.key === "T") {
    event.preventDefault();
    openThemeTree();
  } else if (event.key === "b" || event.key === "B") {
    chooseMode(nextMode());
  } else if ((event.key === "c" || event.key === "C") && overlayKind === "win") {
    continuePlaying();
  }
}

// Touches can swipe from anywhere on the page, so a swipe that starts just off
// the board still moves the tiles instead of scrolling. A mouse drag must start
// on the board. Buttons and dialogs keep their own touches, except the tiers
// in the tier list: they sit where a thumb rests on a tablet, so a swipe
// can start on one while a tap still shows its fact.
function watchSwipes() {
  const app = document.querySelector(".app");
  let start = null;
  app.addEventListener("pointerdown", (event) => {
    swipeEnded = false;
    if (overlayKind || dialogOpen() || isTetris()) return;
    const onTier = event.target.closest(".tier");
    if (event.pointerType === "mouse") {
      if (event.button !== 0 || !board.contains(event.target)) return;
    } else if (!onTier && event.target.closest("button, dialog, a")) {
      return;
    }
    start = { x: event.clientX, y: event.clientY, id: event.pointerId };
    // Capturing would send a tap's click to the page instead of the tier. A
    // touch stays with the element it started on anyway, and its pointerup
    // still bubbles up to here.
    if (!onTier) app.setPointerCapture(event.pointerId);
  });
  app.addEventListener("pointerup", (event) => {
    if (!start || event.pointerId !== start.id) return;
    const dx = event.clientX - start.x;
    const dy = event.clientY - start.y;
    start = null;
    if (Math.max(Math.abs(dx), Math.abs(dy)) < SWIPE_MIN_PX) return;
    swipeEnded = true;
    if (Math.abs(dx) >= Math.abs(dy)) {
      move(dx > 0 ? DIRECTIONS.ArrowRight : DIRECTIONS.ArrowLeft);
    } else {
      move(dy > 0 ? DIRECTIONS.ArrowDown : DIRECTIONS.ArrowUp);
    }
  });
  app.addEventListener("pointercancel", () => {
    start = null;
  });
}

// Two-finger trackpad swipes over the board move the tiles, and sideways ones
// never go back or forward a page. style.css also stops that, except in Safari,
// which decides from a gesture's first event, so every event counts here.
function watchTrackpad() {
  const tracker = trackpad.createSwipeTracker();
  // A gesture belongs to where it began, so momentum from scrolling the page
  // doesn't move the tiles when the board arrives under the pointer.
  let onBoard = false;
  window.addEventListener("wheel", (event) => {
    // Leave pinches alone, and panning around a page that's zoomed in.
    if (event.ctrlKey || (window.visualViewport?.scale ?? 1) > 1.01) return;
    // Firefox changes the units to pixels if the deltas are read first.
    const { deltaMode } = event;
    const { deltaX, deltaY, wheelDeltaY } = event;
    const blocked = Boolean(overlayKind) || dialogOpen() || isTetris();
    const { dx, dy } = trackpad.fingerMovement(event, event.webkitDirectionInvertedFromDevice, navigator.maxTouchPoints > 0);
    const { began, swipe } = tracker.feed(dx, dy, event.timeStamp, event.momentum === true);
    if (began) {
      onBoard = !blocked && !event.shiftKey && board.contains(event.target) &&
        !trackpad.isMouseWheel({ deltaX, deltaY, deltaMode, wheelDeltaY });
    }
    const sideways = Math.abs(deltaX) >= Math.abs(deltaY) && !scrollsSideways(event.target, deltaX);
    if (event.cancelable && (onBoard || sideways)) event.preventDefault();
    if (swipe && onBoard && !blocked) move(DIRECTIONS[swipe]);
  }, { passive: false });
}

// Whether something under the pointer, such as the theme tree, can still
// scroll sideways the way a wheel event asks.
function scrollsSideways(target, deltaX) {
  for (let element = target; element instanceof Element; element = element.parentElement) {
    const room = element.scrollWidth - element.clientWidth;
    if (room < 1 || !/auto|scroll/.test(getComputedStyle(element).overflowX)) continue;
    // Positions can be fractions, so the end may be just under `room`.
    if (deltaX > 0 ? element.scrollLeft < room - 1 : element.scrollLeft > 0) return true;
  }
  return false;
}

// Shows the instructions for this board and device, and describes the board
// with them. The ids name each paragraph rather than #help, because a
// description taken from a closed popover would read out all of them.
function renderHelp() {
  const current = `${isTetris() ? "tetris-" : ""}${coarsePointer.matches ? "touch" : "key"}-help`;
  for (const text of byId("help").children) text.hidden = text.id !== current;
  board.setAttribute("aria-describedby", current);
  helpButton.setAttribute("aria-describedby", current);
}

let helpPinned = false; // A click opened the popover, so it stays when the pointer leaves.
let helpTimer = null;

const helpOpen = () => helpTip.classList.contains("open");

function openHelp() {
  clearTimeout(helpTimer);
  helpTip.classList.add("open");
  helpButton.setAttribute("aria-expanded", "true");
}

function closeHelp() {
  clearTimeout(helpTimer);
  helpPinned = false;
  helpTip.classList.remove("open");
  helpButton.setAttribute("aria-expanded", "false");
}

// The "?" by the title. The popover is inside #help-tip, so the pointer can
// move into it, and closing waits a moment for the gap between the two.
function setupHelp() {
  helpTip.addEventListener("pointerenter", (event) => {
    if (event.pointerType !== "touch") openHelp();
  });
  helpTip.addEventListener("pointerleave", (event) => {
    if (event.pointerType === "touch" || helpPinned || helpButton.matches(":focus-visible")) return;
    clearTimeout(helpTimer);
    helpTimer = setTimeout(closeHelp, HELP_LINGER_MS);
  });
  helpButton.addEventListener("focus", () => {
    if (helpButton.matches(":focus-visible")) openHelp();
  });
  // Selecting text in the popover takes focus too, and shouldn't close it.
  helpButton.addEventListener("blur", () => {
    if (!helpTip.matches(":hover")) closeHelp();
  });
  helpButton.addEventListener("click", (event) => {
    // Hovering or focus has usually opened it already. A mouse click then keeps
    // it open, and a key press (which has no click count) closes it.
    if (helpPinned || (helpOpen() && event.detail === 0)) {
      closeHelp();
    } else {
      openHelp();
      helpPinned = true;
    }
  });
  document.addEventListener("pointerdown", (event) => {
    if (helpOpen() && !helpTip.contains(event.target)) closeHelp();
  });
  coarsePointer.addEventListener("change", renderHelp);
}

// Moves the controls that phones hide from the page into the settings and
// info dialogs, and back when the screen changes, as when a phone unfolds.
// They're the same elements, so nothing else needs to know where they are.
const homes = new Map(); // Marks each control's place on the page.
function placeControls() {
  settingsDialog.close();
  infoDialog.close();
  for (const slot of document.querySelectorAll("[data-holds]")) {
    const part = byId(slot.dataset.holds);
    if (!homes.has(part)) {
      homes.set(part, document.createComment(part.id));
      part.before(homes.get(part));
    }
    if (phone.matches) slot.append(part);
    else homes.get(part).after(part);
  }
  if (!phone.matches) byId("tiers").after(tierFact);
}

// Opens a phone dialog over a game that waits: Tetris pauses, and its overlay
// has a Resume button for afterwards.
function openSheet(dialog) {
  if (isTetris()) tetris.setPaused(true);
  settle();
  dialog.showModal();
}

function openInfo() {
  openSheet(infoDialog);
  showHighestTier();
}

function showHighestTier() {
  chosenTier = null;
  renderFact();
  tierFact.parentElement.scrollIntoView({ block: "start" });
}

// The account button is inside the settings on phones, so when it says a save
// needs attention, the settings icon shows a dot.
function renderSettingsHint() {
  const state = byId("account-button").textContent;
  const waiting = state !== "Account";
  settingsButton.classList.toggle("hint", waiting);
  settingsButton.setAttribute("aria-label", waiting ? `Settings: ${state}` : "Settings");
}

function setupPhone() {
  placeControls();
  phone.addEventListener("change", () => {
    placeControls();
    renderFact();
  });
  settingsButton.addEventListener("click", () => openSheet(settingsDialog));
  byId("info-button").addEventListener("click", openInfo);
  closeOnBackdrop(settingsDialog);
  closeOnBackdrop(infoDialog);
  new MutationObserver(renderSettingsHint).observe(byId("account-button"), { childList: true, characterData: true, subtree: true });
}

const dialogOpen = () => settingsDialog.open || infoDialog.open || themeDialog.open || colorsDialog.open || unlockDialog.open || accountDialog.open;

// A click on the backdrop lands on the dialog itself, outside its content box.
function closeOnBackdrop(dialog) {
  dialog.addEventListener("click", (event) => {
    if (event.target !== dialog) return;
    const box = dialog.getBoundingClientRect();
    const inside = event.clientX >= box.left && event.clientX <= box.right &&
      event.clientY >= box.top && event.clientY <= box.bottom;
    if (!inside) dialog.close();
  });
}

function loadColors() {
  try {
    const id = cloud.getItem(COLORS_KEY);
    if (COLOR_SCHEMES.some((scheme) => scheme.id === id)) return id;
  } catch {
    // Blocked storage just means the default colors.
  }
  return "auto";
}

function saveColors() {
  try {
    cloud.setItem(COLORS_KEY, currentColors);
  } catch {
    // Forgotten colors should never interrupt the game.
  }
}

// Colors can change at any time, because they never touch the game. The swap
// is instant, with no transition.
function applyColors(id) {
  currentColors = id;
  if (id === "auto") delete document.documentElement.dataset.colors;
  else document.documentElement.dataset.colors = id;
  // The browser's own bars match the page.
  const space = getComputedStyle(document.documentElement).getPropertyValue("--space").trim();
  document.querySelector('meta[name="theme-color"]').content = space;
  tetris?.refresh();
}

// One radio button per scheme, so arrow keys move between them natively and
// each choice applies as soon as it's selected.
function buildColorsList() {
  byId("colors-list").replaceChildren(
    ...COLOR_SCHEMES.map((scheme) => {
      const choice = document.createElement("label");
      choice.className = "colors-choice";
      const input = document.createElement("input");
      input.type = "radio";
      input.name = "colors";
      input.value = scheme.id;
      input.addEventListener("change", () => {
        applyColors(scheme.id);
        saveColors();
      });
      choice.append(input, colorsSwatch(scheme.id), createPart("colors-name", scheme.name));
      return choice;
    }),
  );
}

// A small preview of a scheme: its page, board and accent colors. Auto shows
// its dark and light schemes side by side.
function colorsSwatch(id) {
  const swatch = document.createElement("span");
  swatch.className = "colors-swatch";
  swatch.setAttribute("aria-hidden", "true");
  for (const half of id === "auto" ? ["night", "latte"] : [id]) {
    const part = document.createElement("span");
    part.className = "colors-half";
    part.dataset.colors = half;
    part.append(document.createElement("span"));
    swatch.append(part);
  }
  return swatch;
}

function openColors() {
  if (colorsDialog.open) return;
  const checked = colorsDialog.querySelector(`input[value="${currentColors}"]`);
  checked.checked = true;
  colorsDialog.showModal();
  checked.focus();
}

const accountDialog = byId("account-dialog");

function showStatistics() {
  const rows = byId("statistics");
  rows.replaceChildren();
  let games = 0;
  let moves = 0;
  let wins = 0;
  modes.forEach((mode, index) => {
    const stats = cloud.totals(mode.id);
    games += stats.games;
    moves += stats.moves;
    wins += stats.wins;
    const row = rows.insertRow();
    const name = document.createElement("th");
    name.scope = "row";
    name.textContent = mode.name;
    row.append(name);
    for (const value of [stats.games, stats.moves, stats.wins, stats.highest || "–", loadBest(index)]) {
      row.insertCell().textContent = value.toLocaleString();
    }
  });
  const count = (n, label) => n.toLocaleString() + " " + label + (n === 1 ? "" : "s");
  byId("totals").textContent = [count(games, "game"), count(moves, "move"), count(wins, "win")].join(" · ");
}

function setupAccount() {
  const status = byId("account-status");
  const signin = byId("signin");
  const controls = byId("signed-in");
  const question = byId("guest-question");
  const local = "Games and scores stay in this browser.";
  let pending = false;
  let user;

  // Asks whether to add the guest's progress to the account. Resolves to null
  // if the dialog closes without an answer.
  function askGuest() {
    status.textContent = "Signed in.";
    question.hidden = false;
    controls.hidden = true; // The account isn't in use until this is answered.
    byId("guest-yes").focus();
    return new Promise((resolve) => {
      const answer = (value) => {
        question.hidden = true;
        controls.hidden = false;
        accountDialog.removeEventListener("close", dismiss);
        resolve(value);
      };
      const dismiss = () => answer(null);
      byId("guest-yes").onclick = () => answer(true);
      byId("guest-no").onclick = () => answer(false);
      accountDialog.addEventListener("close", dismiss);
    });
  }

  async function update(action = "session") {
    if (pending) return;
    pending = true;
    controls.hidden = signin.hidden = question.hidden = true;
    status.textContent = "Checking account…";
    try {
      if (action === "logout") {
        await cloud.sync(false);
        if (!cloud.canLeave()) {
          controls.hidden = false;
          status.textContent = "Sign-out canceled. Changes are still pending.";
          return;
        }
      }
      const response = await fetch("/api/auth/" + action, {
        method: action === "session" ? "GET" : "POST",
        cache: "no-store",
        signal: AbortSignal.timeout(10000),
      });
      if (!response.ok) throw new Error();
      const account = await response.json();
      controls.hidden = !account.signedIn;
      signin.hidden = account.signedIn || !account.enabled;
      status.textContent = (account.signedIn ? "Signed in with Google. " :
        account.enabled ? "Playing as a guest. " : "Sign-in is unavailable here. ") + local;
      if (account.signedIn) {
        user = account.user;
        if (!cloud.linked() && boardBusy()) {
          status.textContent = "Finish this round, then reopen Account to use your account’s save.";
        } else {
          status.textContent = await cloud.link(user, askGuest);
        }
      } else if (action !== "session") {
        cloud.disconnect(action === "delete" ? user : null);
      } else if (cloud.linked()) {
        cloud.sync();
        status.textContent = "Sign in again to sync. Your changes are saved on this device.";
      }
    } catch {
      status.textContent = "Couldn’t reach your account. Reopen this menu to try again.";
    } finally {
      pending = false;
      // Signing out returns to guest play. Without a session there's nothing
      // to sign out of, so this does.
      byId("guest").hidden = !cloud.linked() || (!controls.hidden && !cloud.signedOut());
    }
  }

  function open() {
    if (isTetris()) tetris.setPaused(true);
    showStatistics();
    accountDialog.showModal();
  }
  byId("account-button").onclick = () => {
    open();
    update();
  };
  byId("guest").onclick = () => cloud.disconnect();
  closeOnBackdrop(accountDialog);
  signin.onsubmit = () => {
    // The falling-block mode saves the chosen board but not an active round.
    if (isTetris() && game.stardust_tetris_started() && !game.stardust_over()) {
      return confirm("Going to Google ends this round. Continue?");
    }
    return true;
  };
  byId("signout").onclick = () => update("logout");
  byId("delete-account").onclick = () => {
    if (confirm("Permanently delete your Stardust account and sign out on all devices? This removes your cloud save. Your guest game stays on this device.")) {
      update("delete");
    }
  };
  const result = new URLSearchParams(location.search).get("login");
  if (result) {
    history.replaceState(null, "", location.pathname);
    open();
    if (result === "success") update();
    else status.textContent = "Google sign-in didn’t finish. Close and reopen Account to try again.";
  }
}

function buildPage() {
  board.tabIndex = -1;

  renderTierList();
  buildThemeTree();
  themeButton.addEventListener("click", openThemeTree);
  themeDialog.addEventListener("keydown", onTreeKeyDown);
  byId("theme-close").addEventListener("click", () => themeDialog.close());
  closeOnBackdrop(themeDialog);
  // Hand the keyboard back to the button that opened the tree.
  themeDialog.addEventListener("close", () => themeButton.focus());

  byId("unlock-yes").addEventListener("click", () => finishUnlock(true));
  byId("unlock-no").addEventListener("click", () => finishUnlock(false));
  // Escape and the backdrop mean "Not now", which returns to the tree.
  closeOnBackdrop(unlockDialog);
  unlockDialog.addEventListener("close", () => {
    byId("unlock-sparkles").replaceChildren();
    if (themeDialog.open) nodeButtons()[Number(unlockDialog.dataset.node)]?.focus();
  });

  boardButton.addEventListener("click", () => chooseMode(nextMode()));

  soundOn = loadSound();
  renderSoundButtons();
  for (const button of document.querySelectorAll(".sound-button")) button.addEventListener("click", toggleSound);

  buildColorsList();
  colorsButton.addEventListener("click", openColors);
  byId("colors-close").addEventListener("click", () => colorsDialog.close());
  closeOnBackdrop(colorsDialog);
  colorsDialog.addEventListener("close", () => colorsButton.focus());

  byId("new-game").addEventListener("click", () => {
    settingsDialog.close(); // It's in there on phones.
    newGame();
  });
  playAgain.addEventListener("click", newGame);
  keepGoing.addEventListener("click", continuePlaying);
  document.addEventListener("keydown", onKeyDown);
  document.addEventListener("keyup", (event) => tetris.keyUp(event));
  byId("pause-button").addEventListener("click", togglePause);
  // A game left behind shouldn't fall while nobody watches.
  const pauseAway = () => {
    tetris.releaseKeys();
    if (isTetris() && game.stardust_tetris_set_paused(1) === 1) settle();
  };
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) pauseAway();
  });
  window.addEventListener("blur", pauseAway);
  setupHelp();
  setupPhone();
  watchSwipes();
  watchTrackpad();
}

// Loads the saved theme and game. Returns whether there was a valid game. If
// not, a fresh one starts on the first mode.
function loadGame() {
  // Before restoring a game: a game in progress can't change theme, but this
  // isn't a change. A locked theme falls back to the default.
  if (game.stardust_set_theme(loadTheme()) !== 1) game.stardust_set_theme(0);
  const restored = restoreGame();
  if (!restored) game.stardust_set_mode(0, loadBest(0));
  // A saved theme that doesn't fit the saved board leaves the default, and
  // stays saved for when the player returns to a board it fits.
  currentTheme = game.stardust_theme();
  return restored;
}

// A slide or a Tetris round shouldn't have its board replaced under it.
const boardBusy = () => settleTimer !== null ||
  (isTetris() && game.stardust_tetris_started() === 1 && game.stardust_over() === 0);

// Catches the page up with a save merged from another device. Unlocks and
// bests never touch the game. replace means a newer board was played elsewhere.
function cloudChanged(replace) {
  loadUnlocks();
  game.stardust_raise_best(loadBest(game.stardust_mode()));
  byId("best").textContent = game.stardust_best();
  if (replace) {
    applyColors(loadColors());
    game.stardust_new_game(); // Allows changing board and theme.
    game.stardust_set_mode(0, loadBest(0)); // Every theme fits the first board.
    lastLocks = 0;
    levelWon = false;
    loadGame();
    renderCells();
    renderTierList();
    settle();
    byId("status").textContent = "Loaded your latest game from another device.";
  } else {
    renderThemeControl();
  }
  if (themeDialog.open) renderTree();
  if (replace && infoDialog.open) showHighestTier();
  if (accountDialog.open) showStatistics();
}

async function start() {
  // Load the game file from the same release as this script. See web/build.sh.
  const release = new URL(import.meta.url).search;
  requestSavedTheme();
  const response = await fetch(new URL(`stardust.wasm${release}`, import.meta.url));
  if (!response.ok) throw new Error(`Could not load the game (HTTP ${response.status}).`);
  const [{ instance }, { createTetris }, trackpadModule] = await Promise.all([
    response.arrayBuffer().then((bytes) => WebAssembly.instantiate(bytes)),
    import(`./tetris.js${release}`),
    import(`./trackpad.js${release}`),
  ]);
  trackpad = trackpadModule;
  game = instance.exports;

  const [seed] = crypto.getRandomValues(new Uint32Array(1));
  game.stardust_init(seed, loadBest(0));
  modes = readModes(game.memory);
  themes = readThemes(game.memory);
  tree = readTree(game.memory);
  retired = readRetired(game.memory);
  cloud.setTree(
    Object.fromEntries(tree.map((node) => [themes[node.theme].id, node.cost])),
    Object.fromEntries(retired.map(({ id, cost }) => [id, cost])),
  );
  loadUnlocks();
  if (!loadGame()) saveGame(false);
  tetris = createTetris({
    game,
    board,
    canvas: byId("well"),
    themes: () => themes,
    onChange: tetrisChanged,
    isBlocked: () => Boolean(overlayKind) || dialogOpen(),
    onSwipe: () => {
      swipeEnded = true;
    },
  });
  buildPage();
  cloud.startCloud({ busy: boardBusy, changed: cloudChanged });
  setupAccount();
  renderCells();
  settle();
}

applyColors(loadColors());
// Auto's colors follow the device, and so should the browser's bars.
lightDevice.addEventListener("change", () => applyColors(currentColors));

start().catch((error) => {
  console.error(error);
  const message = document.createElement("p");
  message.className = "fatal";
  message.textContent = "Stardust couldn't start. Serve this folder over HTTP, and check that web/build.sh has been run.";
  document.querySelector(".app").replaceChildren(message);
});

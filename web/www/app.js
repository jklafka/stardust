// Connects the page to the game compiled from Rust. `web/src/lib.rs` is the
// other side of this interface, so change the two together.

const SLIDE_MS = 200; // Keep in step with --slide-ms in style.css.
const SWIPE_MIN_PX = 24;
const BEST_KEY = "stardust-best"; // The first mode's. Other modes add their id.
const GAME_KEY = "stardust-game";
const THEME_KEY = "stardust-theme";
const COLORS_KEY = "stardust-colors"; // Also read by the script in index.html's head.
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
const themeWheel = byId("theme-wheel");
const colorsButton = byId("colors-button");
const boardButton = byId("board-button");
const colorsDialog = byId("colors-dialog");
const lightDevice = matchMedia("(prefers-color-scheme: light)");
const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");

let game;
let modes = [];
let themes = [];
let currentTheme = 0;
let settleTimer = null;
let pendingEffects = null;
let overlayKind = null;
let currentColors = "auto";
let swipeEnded = false; // The last touch was a swipe, so the click that follows it isn't a tap.
let highestTier = 0; // The highest rank on the board, 0 before the game starts.
let chosenTier = null; // A tier index the player picked to read about, or null to follow the highest.
let tetris = null; // Tetris's drawing and input. See tetris.js.
let lastLevel = 0; // Tetris's level when the page last caught up, to announce new ones.

const isTetris = () => modes[game.stardust_mode()].tetris;

// Each mode keeps its own best score. The first mode's key predates modes.
const bestKey = (mode) => (mode === 0 ? BEST_KEY : `${BEST_KEY}-${modes[mode].id}`);

function loadBest(mode) {
  try {
    return Number.parseInt(localStorage.getItem(bestKey(mode)), 10) || 0;
  } catch {
    return 0; // Storage can be blocked; the game still works without it.
  }
}

function saveBest(best) {
  try {
    localStorage.setItem(bestKey(game.stardust_mode()), String(best));
  } catch {
    // A lost best score should never interrupt the game.
  }
}

// Every cell of the current board, row by row.
function boardCells() {
  const size = game.stardust_size();
  return Array.from({ length: size * size }, (_, i) => [Math.floor(i / size), i % size]);
}

function saveGame() {
  try {
    if (isTetris()) {
      localStorage.setItem(GAME_KEY, JSON.stringify({ v: GAME_VERSION, mode: TETRIS_ID }));
      return;
    }
    const cells = boardCells();
    localStorage.setItem(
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
    );
  } catch {
    // A game that isn't saved should never interrupt play.
  }
}

// Restores the saved game if it is valid. Returns whether it did. Ranges of
// the board cells are checked in Rust; this only checks the shape and types.
function restoreGame() {
  try {
    const saved = JSON.parse(localStorage.getItem(GAME_KEY));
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
    const id = localStorage.getItem(THEME_KEY);
    const index = themes.findIndex((theme) => theme.id === id);
    return index < 0 ? 0 : index;
  } catch {
    return 0;
  }
}

function saveTheme() {
  try {
    localStorage.setItem(THEME_KEY, themes[currentTheme].id);
  } catch {
    // A forgotten theme should never interrupt the game.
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

function readThemes(memory) {
  const text = (ptr, len) => readText(memory, ptr, len);
  return Array.from({ length: game.stardust_theme_count() }, (_, theme) => ({
    id: text(game.stardust_theme_id_ptr(theme), game.stardust_theme_id_len(theme)),
    name: text(game.stardust_theme_name_ptr(theme), game.stardust_theme_name_len(theme)),
    win: text(game.stardust_theme_win_ptr(theme), game.stardust_theme_win_len(theme)),
    tiers: Array.from({ length: game.stardust_tier_count(theme) }, (_, tier) => ({
      glyph: String.fromCodePoint(game.stardust_tier_glyph(theme, tier)),
      sprite: readSprite(theme, tier),
      label: game.stardust_tier_has_label(theme, tier)
        ? text(game.stardust_tier_label_ptr(theme, tier), game.stardust_tier_label_len(theme, tier))
        : null,
      name: text(
        game.stardust_tier_name_ptr(theme, tier),
        game.stardust_tier_name_len(theme, tier),
      ),
      fact: text(
        game.stardust_tier_fact_ptr(theme, tier),
        game.stardust_tier_fact_len(theme, tier),
      ),
    })),
  }));
}

// A tier's sprite as image data, or null if it's drawn with its glyph.
function readSprite(theme, tier) {
  if (!game.stardust_tier_has_sprite(theme, tier)) return null;
  const width = game.stardust_sprite_width();
  const image = new ImageData(width, game.stardust_sprite_height());
  image.data.forEach((_, byte) => {
    const index = byte >> 2;
    const pixel = game.stardust_tier_sprite_pixel(theme, tier, index % width, Math.floor(index / width));
    image.data[byte] = [(pixel >> 16) & 255, (pixel >> 8) & 255, pixel & 255, pixel ? 255 : 0][byte & 3];
  });
  return image;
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

// A short text label, such as "/ʃ/". Marks around the symbol, such as slashes
// and brackets, get their own spans so the page can style them apart.
function createLabel(text) {
  const label = document.createElement("span");
  label.className = "label";
  for (const char of text) {
    label.append("/[]⟨⟩".includes(char) ? createPart("label-mark", char) : char);
  }
  return label;
}

// A tier's picture: its sprite, its label or its glyph, whichever it has.
function createPicture(tier) {
  if (tier.sprite) return createSprite(tier.sprite);
  if (tier.label) return createLabel(tier.label);
  return createPart("glyph", tier.glyph);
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

// Where a theme can be played, such as "4×4 only", or "" if it fits this board.
function fitNote(theme) {
  if (themeFits(theme)) return "";
  const names = modes.filter((_, mode) => themeFits(theme, mode)).map((mode) => mode.name);
  return `${names.join(", ")} only`;
}

// The next theme that fits the board, or the current one if none does.
function nextTheme() {
  for (let step = 1; step < themes.length; step++) {
    const index = (currentTheme + step) % themes.length;
    if (themeFits(index)) return index;
  }
  return currentTheme;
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

  tile.classList.toggle("has-sprite", tier.sprite !== null);
  tile.classList.toggle("has-label", tier.label !== null);
  tile.append(
    createPart("rank", rank),
    createPicture(tier),
    createPart("name", tier.name),
  );
  return tile;
}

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
  document.querySelector(".app").classList.toggle("tetris-mode", isTetris());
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
  document.querySelector(".app").classList.toggle("played", game.stardust_moves() > 0);
  renderFact();
}

const tierButtons = () => [...byId("tier-list").querySelectorAll(".tier")];

// Shows the fact for the tier the player picked, or else for the highest one.
function renderFact() {
  const index = chosenTier ?? Math.max(highestTier, 1) - 1;
  const tier = ladder()[index];
  const fact = byId("tier-fact");
  fact.hidden = !tier.fact;
  fact.replaceChildren(createPart("tier-fact-name", tier.name), ` ${tier.fact}`);
  tierButtons().forEach((button, i) => button.setAttribute("aria-pressed", String(i === chosenTier)));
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
        renderFact();
      });
      const number = document.createElement("span");
      number.className = "number";
      number.textContent = index + 1;
      const picture = createPicture(tier);
      picture.setAttribute("aria-hidden", "true"); // The name says it in words.
      button.append(number, picture, createPart("tier-name", tier.name));
      item.append(button);
      return item;
    }),
  );
}

// A theme's picture: its top tile, as a sprite, a label or a glyph.
function themePicture(theme) {
  return createPicture(theme.tiers[theme.tiers.length - 1]);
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

// Shows which theme is current and whether it can be changed now. While it
// can't, the button is disabled and the note says when it can.
function renderThemeControl() {
  const allowed = game.stardust_can_switch_theme() === 1;
  const theme = themes[currentTheme];
  document.documentElement.dataset.theme = theme.id;
  if (themeButton.dataset.theme !== theme.id) {
    themeButton.dataset.theme = theme.id;
    byId("theme-button-picture").dataset.theme = theme.id;
    byId("theme-button-picture").replaceChildren(themePicture(theme));
    byId("theme-button-name").textContent = theme.name;
    tetris.refresh(); // Its blocks take the theme's colors and pictures.
  }
  themeButton.disabled = !allowed;
  if (allowed) themeButton.removeAttribute("aria-describedby");
  else themeButton.setAttribute("aria-describedby", "theme-note");
  byId("theme-note").hidden = allowed;
  renderBoardControl();
  renderPauseButton();
}

// Builds the wheel: one button per theme, spaced evenly around a circle and
// starting at the top. Works for any number of themes.
function buildThemeWheel() {
  const count = themes.length;
  // Items shrink as more themes share the circle, so neighbors never touch.
  // Sizes are percentages of the wheel; see .theme-wheel in style.css.
  const item = Math.min(28, 64 * Math.sin(Math.PI / Math.max(count, 2)));
  themeWheel.style.setProperty("--item", item.toFixed(2));
  themeWheel.append(
    ...themes.map((theme, index) => {
      const angle = (2 * Math.PI * index) / count - Math.PI / 2;
      const choice = document.createElement("button");
      choice.type = "button";
      choice.className = "theme-choice";
      choice.dataset.index = index;
      choice.style.setProperty("--x", Math.cos(angle).toFixed(4));
      choice.style.setProperty("--y", Math.sin(angle).toFixed(4));
      const picture = document.createElement("span");
      picture.className = "theme-picture";
      picture.dataset.theme = theme.id;
      picture.setAttribute("aria-hidden", "true");
      picture.append(themePicture(theme));
      const tiers = ladder(index);
      const first = tiers[0].name;
      const last = tiers[tiers.length - 1].name;
      choice.append(
        picture,
        createPart("theme-choice-name", theme.name),
        createPart("visually-hidden theme-choice-range", `, ${first} to ${last}`),
      );
      choice.addEventListener("click", () => pickTheme(index));
      choice.addEventListener("focus", () => highlightTheme(index));
      choice.addEventListener("pointerenter", () => highlightTheme(index));
      return choice;
    }),
  );
}

// Moves the highlight, which is also the one wheel item reachable with Tab.
function highlightTheme(index, focus = false) {
  const theme = themes[index];
  const tiers = ladder(index);
  themeWheel.querySelectorAll(".theme-choice").forEach((choice, i) => {
    choice.tabIndex = i === index ? 0 : -1;
    choice.classList.toggle("highlighted", i === index);
    if (i === index && focus) choice.focus();
  });
  byId("theme-hub-name").textContent = theme.name;
  byId("theme-hub-range").textContent =
    `${tiers[0].name} → ${tiers[tiers.length - 1].name}`;
  byId("theme-hub-win").textContent = fitNote(index) || theme.win;
}

function openThemeWheel() {
  if (game.stardust_can_switch_theme() !== 1 || themeDialog.open) return;
  settle(); // Nothing should be moving behind the dialog.
  themeWheel.querySelectorAll(".theme-choice").forEach((choice, i) => {
    if (i === currentTheme) choice.setAttribute("aria-current", "true");
    else choice.removeAttribute("aria-current");
    // The lowest tier, and whether the theme fits, depend on the board, which
    // may have changed. Themes that don't fit stay focusable so the hub can
    // say where they can be played.
    const tiers = ladder(i);
    const note = fitNote(i);
    choice.querySelector(".theme-choice-range").textContent =
      `, ${tiers[0].name} to ${tiers[tiers.length - 1].name}${note ? `, ${note}` : ""}`;
    if (note) choice.setAttribute("aria-disabled", "true");
    else choice.removeAttribute("aria-disabled");
  });
  themeDialog.showModal();
  highlightTheme(currentTheme, true);
}

function pickTheme(index) {
  if (!themeFits(index)) return;
  chooseTheme(index);
  themeDialog.close();
}

// Arrow keys go around the wheel: Left and Up counter-clockwise, Right and
// Down clockwise. Enter and Space press the focused button, and Esc closes.
function onWheelKeyDown(event) {
  const step = { ArrowLeft: -1, ArrowUp: -1, ArrowRight: 1, ArrowDown: 1 }[event.key];
  if (!step) return;
  event.preventDefault();
  const highlighted = themeWheel.querySelector(".theme-choice.highlighted");
  const index = highlighted ? Number(highlighted.dataset.index) : currentTheme;
  highlightTheme((index + step + themes.length) % themes.length, true);
}

// Changes the theme if the game allows it. Redraws everything at once.
function chooseTheme(index) {
  if (index === currentTheme || game.stardust_set_theme(index) !== 1) return;
  settle(); // Finish any slide first, so nothing animates across the switch.
  currentTheme = index;
  saveTheme();
  renderTierList();
  renderTiles(null);
  renderStats();
  if (overlayKind) writeOverlay();
  renderThemeControl();
}

// Starts a new game on another board if the game allows it now. Each board
// has its own best score.
function chooseMode(index) {
  if (index === game.stardust_mode() || game.stardust_can_switch_mode() !== 1) return;
  settle(); // Finish any slide first, so nothing animates across the switch.
  if (game.stardust_set_mode(index, loadBest(index)) !== 1) return;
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
  // Tiles can only slide from a position the browser has already drawn. At rest they
  // have one. If a slide is running, finish it and make the browser register the result.
  if (settleTimer !== null) {
    settle();
    tilesLayer.getBoundingClientRect();
  }
  const bestBefore = game.stardust_best();
  if (!game.stardust_try_move(direction)) return;
  saveGame();
  if (game.stardust_best() !== bestBefore) saveBest(game.stardust_best());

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

function newGame() {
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
  if (game.stardust_best() > loadBest(game.stardust_mode())) saveBest(game.stardust_best());
  const level = game.stardust_tetris_level();
  if (level !== lastLevel) {
    lastLevel = level;
    const tier = ladder()[game.stardust_tetris_level_tier(level)];
    byId("status").textContent = `Level ${level}: ${tier.name}.`;
  }
  renderStats();
  renderOverlay();
  renderThemeControl();
}

function onKeyDown(event) {
  if (event.ctrlKey || event.metaKey || event.altKey) return;
  if (themeDialog.open || colorsDialog.open) return; // Dialogs have their own keys, and the game waits behind them.
  if (isTetris()) {
    if (event.key === "p" || event.key === "P" || event.key === "Escape") {
      togglePause();
      return;
    }
    if ((event.key === "c" || event.key === "C") && overlayKind === "win") {
      continuePlaying();
      return;
    }
    if (!overlayKind && tetris.keyDown(event)) return;
  }
  if (event.key in DIRECTIONS) {
    if (isTetris()) return;
    event.preventDefault();
    move(DIRECTIONS[event.key]);
  } else if (event.key === "n" || event.key === "N") {
    newGame();
  } else if (event.key === "t" || event.key === "T") {
    if (game.stardust_can_switch_theme() === 1) chooseTheme(nextTheme());
  } else if (event.key === "b" || event.key === "B") {
    chooseMode(nextMode());
  } else if ((event.key === "c" || event.key === "C") && overlayKind === "win") {
    continuePlaying();
  }
}

// Touches can swipe from anywhere on the page, so a swipe that starts just off
// the board still moves the tiles instead of scrolling. A mouse drag must start
// on the board. Buttons and dialogs keep their own touches, except the tiers
// in the tier list: they sit where a thumb rests on a big phone, so a swipe
// can start on one while a tap still shows its fact.
function watchSwipes() {
  const app = document.querySelector(".app");
  let start = null;
  app.addEventListener("pointerdown", (event) => {
    swipeEnded = false;
    if (overlayKind || themeDialog.open || colorsDialog.open || isTetris()) return;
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
    const id = localStorage.getItem(COLORS_KEY);
    if (COLOR_SCHEMES.some((scheme) => scheme.id === id)) return id;
  } catch {
    // Blocked storage just means the default colors.
  }
  return "auto";
}

function saveColors() {
  try {
    localStorage.setItem(COLORS_KEY, currentColors);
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

function buildPage() {
  board.tabIndex = -1;

  renderTierList();
  buildThemeWheel();
  themeButton.addEventListener("click", openThemeWheel);
  themeDialog.addEventListener("keydown", onWheelKeyDown);
  byId("theme-close").addEventListener("click", () => themeDialog.close());
  closeOnBackdrop(themeDialog);
  // Hand the keyboard back to the button that opened the wheel.
  themeDialog.addEventListener("close", () => themeButton.focus());

  boardButton.addEventListener("click", () => chooseMode(nextMode()));

  buildColorsList();
  colorsButton.addEventListener("click", openColors);
  byId("colors-close").addEventListener("click", () => colorsDialog.close());
  closeOnBackdrop(colorsDialog);
  colorsDialog.addEventListener("close", () => colorsButton.focus());

  byId("new-game").addEventListener("click", newGame);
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
  watchSwipes();
}

async function start() {
  // Load the game file from the same release as this script. See web/build.sh.
  const release = new URL(import.meta.url).search;
  const response = await fetch(new URL(`stardust.wasm${release}`, import.meta.url));
  if (!response.ok) throw new Error(`Could not load the game (HTTP ${response.status}).`);
  const [{ instance }, { createTetris }] = await Promise.all([
    response.arrayBuffer().then((bytes) => WebAssembly.instantiate(bytes)),
    import(`./tetris.js${release}`),
  ]);
  game = instance.exports;

  const [seed] = crypto.getRandomValues(new Uint32Array(1));
  game.stardust_init(seed, loadBest(0));
  modes = readModes(game.memory);
  themes = readThemes(game.memory);
  // Before restoring a game: a game in progress can't change theme, but this isn't a change.
  currentTheme = loadTheme();
  game.stardust_set_theme(currentTheme);
  if (!restoreGame()) {
    // A missing or invalid save means a fresh game on the first mode.
    game.stardust_set_mode(0, loadBest(0));
    saveGame();
  }
  // A saved theme that doesn't fit the saved board leaves the default, and
  // stays saved for when the player returns to a board it fits.
  currentTheme = game.stardust_theme();
  tetris = createTetris({
    game,
    board,
    canvas: byId("well"),
    themes: () => themes,
    onChange: tetrisChanged,
    isBlocked: () => Boolean(overlayKind) || themeDialog.open || colorsDialog.open,
    onSwipe: () => {
      swipeEnded = true;
    },
  });
  buildPage();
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

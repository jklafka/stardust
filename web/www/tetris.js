// Tetris on the page: drawing the well, keys with auto-repeat, touch gestures
// and the frame loop. The rules live in Rust (core/src/tetris.rs), reached
// through the stardust_tetris_* exports in web/src/lib.rs, so change those
// together with this file. app.js owns everything Tetris shares with the merge
// game: the header, overlay, theme and board controls, tier list and saving.

const ACTIONS = { left: 0, right: 1, soft: 2, hard: 3, clockwise: 4, counterclockwise: 5, hold: 6 };
const KEYS = {
  ArrowLeft: "left", a: "left", A: "left", j: "left", J: "left",
  ArrowRight: "right", d: "right", D: "right", l: "right", L: "right",
  ArrowDown: "soft", s: "soft", S: "soft", k: "soft", K: "soft",
  ArrowUp: "clockwise", w: "clockwise", W: "clockwise", i: "clockwise", I: "clockwise",
  x: "clockwise", X: "clockwise",
  z: "counterclockwise", Z: "counterclockwise",
  " ": "hard",
  c: "hold", C: "hold", Shift: "hold",
};
// Held keys repeat on their own timer, because browsers' key repeat starts late
// and varies. Moving sideways waits a moment first, so one tap moves one cell.
const REPEAT_DELAY_MS = { left: 170, right: 170, soft: 50 };
const REPEAT_MS = { left: 50, right: 50, soft: 50 };
// A long pause, such as a hidden tab, shouldn't drop pieces all at once.
const MAX_FRAME_MS = 100;
const TAP_MAX_PX = 10;
const TAP_MAX_MS = 300;
const FLICK_PX_PER_MS = 0.8;

const coarsePointer = matchMedia("(pointer: coarse)");

// `themes` is app.js's list, with each tier's glyph and sprite. `onChange` is
// called whenever the score, level, pause or end of the game may have
// changed, so the page can catch up. `isBlocked` says whether a dialog or
// the overlay is taking input, and `onSwipe` tells the page a gesture moved
// the piece, so the click that follows isn't taken as a tap.
export function createTetris({ game, board, canvas, themes, onChange, isBlocked, onSwipe }) {
  const context = canvas.getContext("2d");
  const blocks = new Map(); // Drawn blocks by piece, size and kind, reused every frame.
  const sprites = new Map(); // Tier sprites as canvases, by theme and tier.
  let active = false;
  let frame = null;
  let lastTime = 0;
  let held = null; // { action, nextAt }
  let gesture = null;
  let colors = null;
  let layout = null;
  let seen = "";

  const piece = (code) => code - 1;
  const unpack = (packed) => [(packed & 255) - 4, packed >> 8];
  const running = () =>
    game.stardust_tetris_started() === 1 && game.stardust_tetris_paused() === 0 &&
    game.stardust_over() === 0 && game.stardust_showing_win() === 0;

  function readColors() {
    const style = getComputedStyle(document.documentElement);
    const token = (name) => style.getPropertyValue(name).trim();
    colors = {
      tiles: Array.from({ length: 12 }, (_, i) => token(`--tile-${i + 1}`)),
      inks: Array.from({ length: 12 }, (_, i) => token(`--ink-${i + 1}`)),
      labelFont: token("--label-font") || "serif",
      empty: token("--empty"),
      text: token("--text"),
      muted: token("--muted"),
      panel: token("--panel"),
      space: token("--space"),
    };
  }

  // Fits the well, hold and preview into the square board at whole pixels.
  function measure() {
    const side = board.clientWidth;
    const ratio = window.devicePixelRatio || 1;
    canvas.width = Math.round(side * ratio);
    canvas.height = Math.round(side * ratio);
    const gap = Math.round(side * 0.022);
    const cell = Math.floor((side - 2 * gap) / game.stardust_tetris_height());
    const wellWidth = cell * game.stardust_tetris_width();
    const wellHeight = cell * game.stardust_tetris_height();
    const wellX = Math.round((side - wellWidth) / 2);
    const wellY = Math.round((side - wellHeight) / 2);
    const sideWidth = wellX - 2 * gap;
    const mini = Math.floor(Math.min(cell * 0.8, sideWidth / 4.4));
    layout = { side, ratio, gap, cell, wellX, wellY, wellWidth, wellHeight, sideWidth, mini };
    blocks.clear();
  }

  function spriteCanvas(theme, tier, image) {
    const key = `${theme}:${tier}`;
    if (!sprites.has(key)) {
      const sprite = document.createElement("canvas");
      sprite.width = image.width;
      sprite.height = image.height;
      sprite.getContext("2d")?.putImageData(image, 0, 0);
      sprites.set(key, sprite);
    }
    return sprites.get(key);
  }

  // A tier's sprite, label or glyph, centered on (x, y) in a square of `size`.
  function picture(draw, tierIndex, x, y, size) {
    const theme = game.stardust_theme();
    const tier = themes()[theme].tiers[tierIndex];
    if (tier.sprite) {
      // Whole multiples of the sprite's height keep its pixels even, when they fit.
      const fit = Math.floor(size * 0.86);
      const height = Math.floor(fit / tier.sprite.height) * tier.sprite.height || fit;
      const width = Math.round((height * tier.sprite.width) / tier.sprite.height);
      draw.imageSmoothingEnabled = false;
      draw.drawImage(spriteCanvas(theme, tierIndex, tier.sprite), x - width / 2, y - height / 2, width, height);
    } else if (tier.label) {
      // Labels such as "/ʃ/" shrink to fit, in the tier's ink and the theme's label font.
      const font = (scale) => `600 ${Math.round(size * 0.42 * scale)}px ${colors.labelFont}`;
      draw.font = font(1);
      draw.font = font(Math.min(1, (size * 0.86) / draw.measureText(tier.label).width));
      draw.fillStyle = colors.inks[tierIndex];
      draw.textAlign = "center";
      draw.textBaseline = "middle";
      draw.fillText(tier.label, x, y);
    } else {
      draw.font = `${Math.round(size * 0.62)}px system-ui, "Apple Color Emoji", "Segoe UI Emoji", "Noto Color Emoji", sans-serif`;
      draw.textAlign = "center";
      draw.textBaseline = "middle";
      draw.fillText(tier.glyph, x, y + size * 0.04);
    }
  }

  // A piece's block at a size in CSS pixels: its tier's color with the tier's
  // sprite or glyph on it. Ghost blocks are the color alone.
  function block(code, size, ghost = false) {
    const key = `${code}:${size}:${ghost}`;
    if (blocks.has(key)) return blocks.get(key);
    const { ratio } = layout;
    const tierIndex = game.stardust_tetris_piece_tier(code);
    const pixels = Math.round(size * ratio);
    const image = document.createElement("canvas");
    image.width = pixels;
    image.height = pixels;
    const draw = image.getContext("2d");
    const inset = Math.max(1, Math.round(ratio));
    draw.fillStyle = colors.tiles[tierIndex];
    draw.beginPath();
    draw.roundRect(inset / 2, inset / 2, pixels - inset, pixels - inset, pixels * 0.18);
    draw.fill();
    if (!ghost && size >= 12) picture(draw, tierIndex, pixels / 2, pixels / 2, pixels);
    blocks.set(key, image);
    return image;
  }

  // A piece on its own, as in the hold and preview, centered in a box.
  function drawShape(code, x, y, width, height, size, dim) {
    const cells = Array.from({ length: 4 }, (_, i) => {
      const packed = game.stardust_tetris_shape_cell(code, i);
      return [packed & 15, (packed >> 4) & 15];
    });
    const rows = cells.map(([r]) => r);
    const cols = cells.map(([, c]) => c);
    const top = Math.min(...rows);
    const left = Math.min(...cols);
    const shapeWidth = (Math.max(...cols) - left + 1) * size;
    const shapeHeight = (Math.max(...rows) - top + 1) * size;
    const originX = Math.round(x + (width - shapeWidth) / 2);
    const originY = Math.round(y + (height - shapeHeight) / 2);
    context.globalAlpha = dim ? 0.4 : 1;
    for (const [r, c] of cells) {
      context.drawImage(block(code, size), originX + (c - left) * size, originY + (r - top) * size, size, size);
    }
    context.globalAlpha = 1;
  }

  function label(text, x, y, size, color = colors.muted, weight = 700) {
    context.fillStyle = color;
    context.font = `${weight} ${size}px system-ui, -apple-system, "Segoe UI", sans-serif`;
    context.textAlign = "center";
    context.textBaseline = "top";
    context.fillText(text, x, y);
  }

  function draw() {
    if (!active || !layout || !colors) return;
    const { side, ratio, gap, cell, wellX, wellY, wellWidth, wellHeight, sideWidth, mini } = layout;
    context.setTransform(ratio, 0, 0, ratio, 0, 0);
    context.clearRect(0, 0, side, side);

    // Empty cells, then settled blocks.
    const width = game.stardust_tetris_width();
    const height = game.stardust_tetris_height();
    context.fillStyle = colors.empty;
    for (let r = 0; r < height; r += 1) {
      for (let c = 0; c < width; c += 1) {
        const x = wellX + c * cell;
        const y = wellY + r * cell;
        const code = game.stardust_tetris_cell(r, c);
        if (code) {
          context.drawImage(block(code, cell), x, y, cell, cell);
        } else {
          context.beginPath();
          context.roundRect(x + 1, y + 1, cell - 2, cell - 2, cell * 0.15);
          context.fill();
        }
      }
    }

    // The ghost, then the falling piece. Rows above the well aren't drawn.
    const code = game.stardust_tetris_piece();
    if (game.stardust_over() === 0) {
      context.globalAlpha = 0.3;
      for (let i = 0; i < 4; i += 1) {
        const [r, c] = unpack(game.stardust_tetris_ghost_cell(i));
        if (r >= 0) context.drawImage(block(code, cell, true), wellX + c * cell, wellY + r * cell, cell, cell);
      }
      context.globalAlpha = 1;
      for (let i = 0; i < 4; i += 1) {
        const [r, c] = unpack(game.stardust_tetris_piece_cell(i));
        if (r >= 0) context.drawImage(block(code, cell), wellX + c * cell, wellY + r * cell, cell, cell);
      }
    }

    // Left: hold, level and lines, and the level's tier. Right: the next pieces.
    const text = Math.max(10, Math.round(cell * 0.5));
    const big = Math.max(14, Math.round(cell * 0.85));
    const leftX = gap + sideWidth / 2;
    const rightX = wellX + wellWidth + gap;
    const box = mini * 3;
    let y = wellY;
    label("HOLD", leftX, y, text);
    y += text * 1.5;
    const heldCode = game.stardust_tetris_held();
    if (heldCode) drawShape(heldCode, gap, y, sideWidth, box, mini, game.stardust_tetris_can_hold() === 0);
    y += box + text;
    label("LEVEL", leftX, y, text);
    y += text * 1.4;
    const level = game.stardust_tetris_level();
    label(String(level), leftX, y, big, colors.text);
    y += big * 1.4;
    const tierIndex = game.stardust_tetris_level_tier(level);
    const tierSize = Math.min(sideWidth, mini * 2.4);
    context.fillStyle = colors.tiles[tierIndex];
    context.beginPath();
    context.roundRect(leftX - tierSize / 2, y, tierSize, tierSize, tierSize * 0.18);
    context.fill();
    picture(context, tierIndex, leftX, y + tierSize / 2, tierSize);
    y += tierSize + text;
    label("LINES", leftX, y, text);
    y += text * 1.4;
    label(String(game.stardust_tetris_lines()), leftX, y, big, colors.text);

    y = wellY;
    label("NEXT", rightX + sideWidth / 2, y, text);
    y += text * 1.5;
    for (let i = 0; i < game.stardust_tetris_preview_count(); i += 1) {
      const next = game.stardust_tetris_preview(i);
      if (next) drawShape(next, rightX, y, sideWidth, box, mini, false);
      y += box;
    }

    // Before the first move, say how to start, on a band across the well.
    if (game.stardust_tetris_started() === 0 && game.stardust_over() === 0) {
      const bandHeight = text * 3;
      const bandY = wellY + wellHeight / 2 - bandHeight / 2;
      context.fillStyle = colors.panel;
      context.globalAlpha = 0.92;
      context.fillRect(wellX, bandY, wellWidth, bandHeight);
      context.globalAlpha = 1;
      const prompt = coarsePointer.matches ? "Tap or swipe to start" : "Press a key to start";
      label(prompt, wellX + wellWidth / 2, bandY + text, text, colors.text);
    }
  }

  // Tells the page when anything it shows has changed.
  function report() {
    const now = [
      game.stardust_score(), game.stardust_best(), game.stardust_tetris_level(),
      game.stardust_tetris_locks(), game.stardust_tetris_paused(), game.stardust_tetris_started(),
      game.stardust_over(), game.stardust_showing_win(),
    ].join();
    if (now !== seen) {
      seen = now;
      onChange();
    }
  }

  function tick(time) {
    frame = null;
    if (!active) return;
    const elapsed = Math.min(time - lastTime, MAX_FRAME_MS);
    lastTime = time;
    if (held && time >= held.nextAt) {
      game.stardust_tetris_act(ACTIONS[held.action]);
      held.nextAt = Math.max(held.nextAt + REPEAT_MS[held.action], time);
    }
    game.stardust_tetris_tick(elapsed);
    draw();
    report();
    if (running()) frame = requestAnimationFrame(tick);
  }

  function ensureRunning() {
    if (frame === null && active && running()) {
      lastTime = performance.now();
      frame = requestAnimationFrame(tick);
    }
  }

  function act(name) {
    const changed = game.stardust_tetris_act(ACTIONS[name]) === 1;
    draw();
    report();
    ensureRunning();
    return changed;
  }

  function keyDown(event) {
    const action = KEYS[event.key];
    if (!action) return false;
    event.preventDefault();
    // Space and Enter would also press a focused button, such as the board's.
    if (document.activeElement instanceof HTMLButtonElement) document.activeElement.blur();
    if (event.repeat) return true; // Held keys repeat on our own timer.
    act(action);
    held = action in REPEAT_MS ? { action, key: event.key.toLowerCase(), nextAt: performance.now() + REPEAT_DELAY_MS[action] } : null;
    return true;
  }

  function keyUp(event) {
    if (held && KEYS[event.key] === held.action) held = null;
  }

  // Touch and mouse: a drag moves the piece a column or row per cell it
  // covers, a quick flick down drops it, a swipe up holds it, and a tap turns
  // it. A drag sticks to the direction it starts in, so a flick down doesn't
  // also nudge the piece sideways.
  function pointerDown(event) {
    if (!active || isBlocked()) return;
    if (event.pointerType === "mouse") {
      if (event.button !== 0 || !board.contains(event.target)) return;
    } else if (event.target.closest("button:not(.tier), dialog, a, .help-tip")) {
      return;
    }
    gesture = {
      id: event.pointerId,
      x: event.clientX,
      y: event.clientY,
      anchorX: event.clientX,
      anchorY: event.clientY,
      time: performance.now(),
      axis: null,
      onTier: Boolean(event.target.closest(".tier")),
    };
  }

  function pointerMove(event) {
    if (!gesture || event.pointerId !== gesture.id) return;
    const dx = event.clientX - gesture.x;
    const dy = event.clientY - gesture.y;
    if (!gesture.axis) {
      if (Math.max(Math.abs(dx), Math.abs(dy)) < TAP_MAX_PX) return;
      gesture.axis = Math.abs(dx) >= Math.abs(dy) ? "x" : "y";
      onSwipe();
    }
    const step = layout.cell;
    if (gesture.axis === "x") {
      while (event.clientX - gesture.anchorX >= step) {
        act("right");
        gesture.anchorX += step;
      }
      while (gesture.anchorX - event.clientX >= step) {
        act("left");
        gesture.anchorX -= step;
      }
    } else {
      while (event.clientY - gesture.anchorY >= step) {
        act("soft");
        gesture.anchorY += step;
      }
    }
  }

  function pointerUp(event) {
    if (!gesture || event.pointerId !== gesture.id) return;
    const done = gesture;
    gesture = null;
    const dy = event.clientY - done.y;
    const elapsed = performance.now() - done.time;
    if (!done.axis) {
      // A tap on a tier shows its fact instead.
      if (elapsed <= TAP_MAX_MS && !done.onTier) act("clockwise");
      return;
    }
    if (done.axis !== "y") return;
    if (dy < -2 * layout.cell) act("hold");
    else if (dy > 2 * layout.cell && dy / elapsed >= FLICK_PX_PER_MS) act("hard");
  }

  function pointerCancel() {
    gesture = null;
  }

  const app = document.querySelector(".app");
  app.addEventListener("pointerdown", pointerDown);
  app.addEventListener("pointermove", pointerMove);
  app.addEventListener("pointerup", pointerUp);
  app.addEventListener("pointercancel", pointerCancel);
  new ResizeObserver(() => {
    if (!active) return;
    measure();
    draw();
  }).observe(board);

  return {
    keyDown,
    keyUp,
    draw,

    // Starts drawing Tetris on the board, as when it becomes the mode.
    activate() {
      active = true;
      seen = "";
      readColors();
      measure();
      draw();
      ensureRunning();
    },

    deactivate() {
      active = false;
      held = null;
      gesture = null;
      if (frame !== null) cancelAnimationFrame(frame);
      frame = null;
    },

    // Rereads the theme's colors and pictures, after the theme or page colors change.
    refresh() {
      if (!active) return;
      readColors();
      blocks.clear();
      draw();
    },

    // Pauses or resumes. Returns whether it changed.
    setPaused(paused) {
      held = null;
      const changed = game.stardust_tetris_set_paused(paused ? 1 : 0) === 1;
      draw();
      report();
      ensureRunning();
      return changed;
    },

    // Picks up after the page changed the game, such as after Keep going.
    resume() {
      seen = "";
      draw();
      ensureRunning();
    },

    // Forgets held keys, as when the window loses focus.
    releaseKeys() {
      held = null;
    },
  };
}

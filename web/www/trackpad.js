// Two-finger trackpad swipes over the board. A browser reports them as wheel
// events, the same as a mouse wheel's, and macOS keeps sending those for a
// second or more after the fingers lift (momentum). Nothing here touches the
// page, so tests/trackpad.mjs can feed it made-up events.

const SWIPE_PX = 30; // How far the fingers' movement must add up to before the tiles move.
const QUIET_MS = 120; // With no events for this long, the next one starts a new gesture.
const RISE = 0.25; // In px/ms: the least speeding up, or speed in a new direction, that counts.
const LARGE_STEP_PX = 100; // Trackpads start gently, so a first step this big is a wheel's notch.

// Follows a stream of finger movements and says when one is a swipe. Each
// gesture gives at most one swipe, as soon as it's long enough. A gesture ends
// after a quiet gap. Its momentum only slows down and never turns, so a clear
// speeding up or turn after it has slowed is a new gesture.
export function createSwipeTracker() {
  let last = null; // The last event that moved: { dx, dy, time, speed, turned, momentum }.
  let x = 0; // The gesture's movement so far, which is also where it's heading.
  let y = 0;
  let swiped = false;
  let peak = 0; // The fastest the gesture has been since its swipe,
  let trough = Infinity; // and the slowest since that peak.

  function begin() {
    x = 0;
    y = 0;
    swiped = false;
    peak = 0;
    trough = Infinity;
  }

  // Whether `event`, with the one before it, starts a new gesture while an
  // earlier one is still sending events. Two events must agree, because one
  // odd event is common, such as after a dropped frame.
  function isNewGesture(event) {
    if (event.momentum) return false;
    if (last.momentum) return true; // The browser says so itself.
    const slower = Math.min(event.speed, last.speed);
    const slowed = trough <= peak / 2;
    if (event.turned && last.turned && slower >= RISE) {
      const reversed = event.dx * x + event.dy * y < 0;
      if (slowed || reversed) return true;
    }
    return slowed && slower > trough * 2 + RISE;
  }

  // Takes how far the fingers moved (right and down are positive), and the
  // event's time in ms. `momentum` is for browsers that report it. Returns
  // whether a new gesture began, and the arrow key a swipe stands for, or null.
  function feed(dx, dy, time, momentum = false) {
    const distance = Math.hypot(dx, dy);
    if (distance === 0) return { began: false, swipe: null };

    let began = !last || time - last.time > QUIET_MS;
    // Browsers merge events that wait for a frame, so compare speeds, not sizes.
    const elapsed = last ? Math.max(time - last.time, 8) : 16;
    const event = { dx, dy, time, momentum, speed: distance / elapsed, turned: false };
    if (began) {
      begin();
    } else if (swiped) {
      // More than 60 degrees away from the gesture's heading.
      event.turned = dx * x + dy * y < 0.5 * distance * Math.hypot(x, y);
      if (isNewGesture(event)) {
        const previous = last;
        began = true;
        begin();
        if (!previous.momentum) {
          x = previous.dx;
          y = previous.dy;
        }
        event.turned = false;
      } else {
        const slowed = trough <= peak / 2;
        const slower = Math.min(event.speed, last.speed);
        if (!slowed && slower > peak) {
          peak = slower;
          trough = slower;
        }
        trough = Math.min(trough, Math.max(event.speed, last.speed));
      }
    }
    if (!event.turned) {
      x += dx;
      y += dy;
    }
    last = event;

    if (swiped || Math.max(Math.abs(x), Math.abs(y)) < SWIPE_PX) return { began, swipe: null };
    swiped = true;
    if (Math.abs(x) >= Math.abs(y)) return { began, swipe: x > 0 ? "ArrowRight" : "ArrowLeft" };
    return { began, swipe: y > 0 ? "ArrowDown" : "ArrowUp" };
  }

  return { feed };
}

// Whether a gesture's first wheel event looks like a mouse wheel, which should
// scroll the page. Browsers don't say, so this can be wrong: a mouse whose
// driver smooths its wheel looks like a trackpad, and so can a fast notch in
// Safari. A Magic Mouse is meant to count as a trackpad.
export function isMouseWheel({ deltaX, deltaY, deltaMode, wheelDeltaY = 0 }) {
  if (deltaMode !== 0) return true; // Lines or pages, as in Firefox.
  if (deltaX !== 0 || deltaY === 0) return false;
  // Chrome gives 120 a notch, whatever the distance. A trackpad gives 3 a pixel.
  if (wheelDeltaY !== 0 && wheelDeltaY % 120 === 0 && Math.abs(wheelDeltaY + 3 * deltaY) > 3) return true;
  // macOS counts a wheel's notches in 65536ths, and Safari makes each one 40px,
  // which leaves odd fractions such as 4.000244140625. Trackpads send whole
  // pixels, or simple fractions when the page is zoomed.
  if (!Number.isInteger(deltaY * 4) && Number.isInteger((deltaY / 40) * 65536)) return true;
  return Math.abs(deltaY) >= LARGE_STEP_PX;
}

// How far the fingers moved, from how far the page would scroll. With natural
// scrolling, the default on Macs, the two are opposite. Only Safari says which
// is on (`inverted`). An iPad's Safari always says false, so ignore it there
// (`touch`). Other browsers leave it out, and get the default.
export function fingerMovement({ deltaX, deltaY }, inverted, touch) {
  const sign = inverted === false && !touch ? 1 : -1;
  return { dx: sign * deltaX, dy: sign * deltaY };
}

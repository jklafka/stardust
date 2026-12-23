import assert from "node:assert/strict";
import test from "node:test";
import { createSwipeTracker, fingerMovement, isMouseWheel } from "../web/www/trackpad.js";

// Builds the events of one swipe: the fingers speed up and slow a little, then
// momentum decays. `angle` is in degrees, 0 to the right and 90 down.
function flick({ start = 0, angle = 0, top = 24, every = 8, decay = 0.95, momentum = 1200, report = false }) {
  const events = [];
  const add = (size, time, coasting) => events.push({
    dx: Math.round(size * Math.cos(angle * Math.PI / 180)),
    dy: Math.round(size * Math.sin(angle * Math.PI / 180)),
    time,
    momentum: report && coasting,
  });
  let time = start;
  for (const part of [0.05, 0.15, 0.35, 0.6, 0.85, 1, 0.95, 0.9]) add(top * part, time += every, false);
  for (let size = top * 0.85; size > 0.5 && time - start < momentum; size *= decay) add(size, time += every, true);
  return events;
}

function swipes(events) {
  const tracker = createSwipeTracker();
  return events.map((e) => tracker.feed(e.dx, e.dy, e.time, e.momentum).swipe).filter(Boolean);
}

const upTo = (events, time) => events.filter((e) => e.time < time);

test("a swipe with its momentum moves once, the way the fingers went", () => {
  for (const [angle, key] of [[0, "ArrowRight"], [90, "ArrowDown"], [180, "ArrowLeft"], [270, "ArrowUp"]]) {
    for (const top of [6, 12, 24, 60, 150]) {
      for (const every of [8, 16]) {
        for (const tilt of [-40, -20, 0, 20, 40]) {
          const events = flick({ angle: angle + tilt, top, every });
          assert.deepEqual(swipes(events), [key], `angle ${angle + tilt}, top ${top}, every ${every}`);
        }
      }
    }
  }
});

test("a swipe acts before the fingers lift, and a nudge does nothing", () => {
  const tracker = createSwipeTracker();
  const at = flick({}).findIndex((e) => tracker.feed(e.dx, e.dy, e.time).swipe);
  assert.ok(at >= 0 && at < 8, `acted at event ${at}`);
  assert.deepEqual(swipes([1, 3, 5, 5, 3, 1].map((dx, i) => ({ dx, dy: 0, time: i * 8 }))), []);
});

test("uneven frames don't turn momentum into a second swipe", () => {
  // Merge runs of events, as a browser does when frames are late.
  for (const runs of [[1, 2], [1, 1, 5], [3, 1, 2, 8], [1, 12]]) {
    const events = flick({ top: 40 });
    const merged = [];
    for (let i = 0, run = 0; i < events.length; run += 1) {
      const group = events.slice(i, i += runs[run % runs.length]);
      merged.push({ dx: group.reduce((sum, e) => sum + e.dx, 0), dy: 0, time: group.at(-1).time });
    }
    assert.deepEqual(swipes(merged), ["ArrowRight"], `runs ${runs}`);
  }
  // Timers that jitter by up to 3ms.
  const jitter = flick({ top: 40 }).map((e, i) => ({ ...e, time: e.time + (i * 7) % 4 }));
  assert.deepEqual(swipes(jitter), ["ArrowRight"]);
});

test("a second swipe during momentum counts, whichever way it goes", () => {
  for (const [angle, key] of [[0, "ArrowRight"], [90, "ArrowDown"], [180, "ArrowLeft"], [270, "ArrowUp"]]) {
    for (const start of [250, 400, 700]) {
      for (const report of [false, true]) {
        const events = [...upTo(flick({ report }), start), ...flick({ start, angle, report })];
        assert.deepEqual(swipes(events), ["ArrowRight", key], `${key} at ${start}, reported ${report}`);
      }
    }
  }
});

test("a quiet gap ends a gesture", () => {
  const one = [2, 8, 14, 14, 8].map((dx, i) => ({ dx, dy: 0, time: i * 8 }));
  const later = (gap) => one.map((e) => ({ ...e, time: e.time + 32 + gap }));
  assert.deepEqual(swipes([...one, ...later(200)]), ["ArrowRight", "ArrowRight"]);
  const tracker = createSwipeTracker();
  assert.equal(tracker.feed(1, 0, 0).began, true);
  assert.equal(tracker.feed(1, 0, 100).began, false);
  assert.equal(tracker.feed(1, 0, 300).began, true);
});

test("reported momentum never starts a swipe", () => {
  const events = flick({ report: true });
  // A burst that would count as a second swipe if the fingers had made it.
  events.push(...[10, 20, 30, 30].map((dx, i) => ({ dx, dy: 0, time: events.at(-1).time + 8 * (i + 1), momentum: true })));
  assert.deepEqual(swipes(events), ["ArrowRight"]);
});

test("mouse wheels are told from trackpads", () => {
  const wheel = (deltaY, wheelDeltaY, more) => ({ deltaX: 0, deltaY, deltaMode: 0, wheelDeltaY, ...more });
  assert.equal(isMouseWheel(wheel(3, -144, { deltaMode: 1 })), true); // Firefox
  assert.equal(isMouseWheel(wheel(100, -120)), true); // Chrome on Windows
  assert.equal(isMouseWheel(wheel(4.000244140625, -120)), true); // Chrome on a Mac
  assert.equal(isMouseWheel(wheel(4.000244140625, -12)), true); // Safari
  assert.equal(isMouseWheel(wheel(-120, undefined)), true); // A large step and nothing else to go by
  for (const delta of [1, 2, 7, 40, -40, 80]) assert.equal(isMouseWheel(wheel(delta, -3 * delta)), false);
  for (const zoom of [0.5, 0.8, 0.9, 1.1, 1.25, 1.5]) {
    for (let delta = 1; delta < 40; delta += 1) {
      assert.equal(isMouseWheel(wheel(delta / zoom, Math.trunc(-3 * delta / zoom))), false, `${delta} at ${zoom}`);
    }
  }
  assert.equal(isMouseWheel({ deltaX: 2, deltaY: 100, deltaMode: 0, wheelDeltaY: -120 }), false);
});

test("direction follows the fingers, with or without natural scrolling", () => {
  const event = { deltaX: 5, deltaY: -3 };
  const natural = { dx: -5, dy: 3 };
  assert.deepEqual(fingerMovement(event, undefined, false), natural); // Chrome and Firefox
  assert.deepEqual(fingerMovement(event, true, false), natural);
  assert.deepEqual(fingerMovement(event, false, false), { dx: 5, dy: -3 });
  assert.deepEqual(fingerMovement(event, false, true), natural); // iPad
});

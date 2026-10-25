import assert from "node:assert/strict";
import { test } from "node:test";

import { createMinuteTick, type TickClock } from "./minute-tick.ts";

function fakeClock(start: number): TickClock & { advance(ms: number): void; pending(): number } {
  let now = start;
  let next = 0;
  const timers = new Map<number, { at: number; run: () => void }>();

  return {
    now: () => now,
    setTimer(run, ms) {
      next += 1;
      timers.set(next, { at: now + ms, run });
      return next;
    },
    clearTimer(id) {
      timers.delete(id);
    },
    advance(ms) {
      const end = now + ms;

      for (;;) {
        const due = [...timers.entries()]
          .filter(([, timer]) => timer.at <= end)
          .toSorted((left, right) => left[1].at - right[1].at)[0];

        if (!due) {
          break;
        }

        timers.delete(due[0]);
        now = due[1].at;
        due[1].run();
      }

      now = end;
    },
    pending: () => timers.size,
  };
}

test("rows share one timer, and nothing runs with no row on screen", () => {
  const clock = fakeClock(Date.UTC(2026, 9, 25, 12, 0, 20));
  const tick = createMinuteTick(clock);

  assert.equal(clock.pending(), 0);

  const stopOne = tick.subscribe(() => {});
  const stopTwo = tick.subscribe(() => {});

  assert.equal(clock.pending(), 1);
  stopOne();
  assert.equal(clock.pending(), 1);
  stopTwo();
  assert.equal(clock.pending(), 0);
});

test("every row hears the next minute boundary, not a drifting interval", () => {
  const clock = fakeClock(Date.UTC(2026, 9, 25, 12, 0, 20));
  const tick = createMinuteTick(clock);
  const heard: number[] = [];

  tick.subscribe(() => heard.push(clock.now()));
  clock.advance(40_000);
  assert.equal(heard.length, 0);
  clock.advance(1_000);
  assert.equal(heard.length, 1);
  assert.equal(heard[0] !== undefined && heard[0] % 60_000 < 1_000, true);
  clock.advance(120_000);
  assert.equal(heard.length, 3);
});

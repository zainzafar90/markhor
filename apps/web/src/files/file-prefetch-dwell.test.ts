import assert from "node:assert/strict";
import { test } from "node:test";

import { createDwell, type Timers } from "./file-prefetch-dwell.ts";

function fakeTimers(): { timers: Timers; fire(): void; pending(): number } {
  const waiting = new Map<number, () => void>();
  let next = 1;

  return {
    timers: {
      set(run) {
        waiting.set(next, run);
        next += 1;

        return next - 1;
      },
      clear: (handle) => void waiting.delete(handle),
    },
    fire() {
      const due = [...waiting.values()];

      waiting.clear();
      due.forEach((run) => run());
    },
    pending: () => waiting.size,
  };
}

test("leaving before the dwell never runs", () => {
  const clock = fakeTimers();
  let runs = 0;
  const dwell = createDwell(clock.timers);

  dwell.enter(() => (runs += 1));
  dwell.leave();
  clock.fire();
  assert.equal(runs, 0);
});

test("resting runs once", () => {
  const clock = fakeTimers();
  let runs = 0;
  const dwell = createDwell(clock.timers);

  dwell.enter(() => (runs += 1));
  clock.fire();
  clock.fire();
  assert.equal(runs, 1);
});

test("sweeping 50 rows leaves one timer and runs only the last", () => {
  const clock = fakeTimers();
  const ran: number[] = [];
  const dwell = createDwell(clock.timers);

  for (let row = 0; row < 50; row += 1) {
    dwell.enter(() => ran.push(row));
  }

  assert.equal(clock.pending(), 1);
  clock.fire();
  assert.deepEqual(ran, [49]);
});

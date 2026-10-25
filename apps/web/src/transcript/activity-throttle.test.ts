import assert from "node:assert/strict";
import { mock, test } from "node:test";

import { createThrottle } from "./activity-throttle.ts";

function setup() {
  mock.timers.enable({ apis: ["setTimeout", "Date"] });

  const calls: number[] = [];
  const throttle = createThrottle(() => calls.push(Date.now()), 250);

  return { calls, throttle };
}

test("the first call after quiet runs at once so the line is not late", () => {
  const { calls, throttle } = setup();

  throttle.call();
  assert.equal(calls.length, 1);
  mock.timers.reset();
});

test("a burst runs once now and once at the end of the gap", () => {
  const { calls, throttle } = setup();

  for (let n = 0; n < 50; n += 1) {
    throttle.call();
    mock.timers.tick(4);
  }

  assert.equal(calls.length, 1);
  mock.timers.tick(250);
  assert.equal(calls.length, 2);
  mock.timers.tick(1_000);
  assert.equal(calls.length, 2);
  mock.timers.reset();
});

test("a steady stream runs at most four times a second", () => {
  const { calls, throttle } = setup();

  for (let n = 0; n < 1_000; n += 1) {
    throttle.call();
    mock.timers.tick(10);
  }

  assert.ok(calls.length <= 41, `ran ${calls.length} times in 10 s`);
  mock.timers.reset();
});

test("cancel drops the pending trailing run", () => {
  const { calls, throttle } = setup();

  throttle.call();
  throttle.call();
  throttle.cancel();
  mock.timers.tick(1_000);
  assert.equal(calls.length, 1);
  mock.timers.reset();
});

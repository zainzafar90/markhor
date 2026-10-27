import assert from "node:assert/strict";
import { afterEach, mock, test } from "node:test";

import { createDeferredStop } from "./transcript-deferred-stop.ts";

afterEach(() => mock.timers.reset());

function counted() {
  mock.timers.enable({ apis: ["setTimeout"] });

  const count = { stops: 0 };

  return { count, deferred: createDeferredStop(), stop: () => (count.stops += 1) };
}

test("a deferred stop runs once the frame is over", () => {
  const { count, deferred, stop } = counted();

  deferred.defer(stop);
  assert.equal(count.stops, 0);
  mock.timers.tick(0);
  assert.equal(count.stops, 1);
});

test("a layout change in the frame cancels the stop", () => {
  const { count, deferred, stop } = counted();

  deferred.defer(stop);
  deferred.cancel();
  mock.timers.tick(10);
  assert.equal(count.stops, 0);
});

test("deferring twice stops once", () => {
  const { count, deferred, stop } = counted();

  deferred.defer(stop);
  deferred.defer(stop);
  mock.timers.tick(10);
  assert.equal(count.stops, 1);
});

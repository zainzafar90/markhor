import assert from "node:assert/strict";
import { test } from "node:test";

import { visibleTextWindow, visibleWindow } from "./find-visible-window.ts";

const horizontalRect = (at: number) => ({ top: 0, bottom: 20, left: at * 10, right: at * 10 + 10 });

test("one enormous unwrapped line only paints its visible columns", () => {
  assert.deepEqual(
    visibleTextWindow(1_000_000, horizontalRect, { top: 0, bottom: 100, left: 500, right: 600 }),
    { start: 49, end: 61 },
  );
});

test("dense text only paints characters within the viewport", () => {
  let reads = 0;
  const rectAt = (at: number) => {
    reads += 1;

    return { top: at * 10, bottom: at * 10 + 10 };
  };

  assert.deepEqual(visibleWindow(1_000_000, rectAt, { top: 500, bottom: 600 }), {
    start: 49,
    end: 61,
  });
  assert.ok(reads < 50);
});

test("text outside the viewport has an empty paint window", () => {
  assert.deepEqual(
    visibleWindow(10, (at) => ({ top: at, bottom: at + 1 }), { top: 100, bottom: 200 }),
    { start: 10, end: 10 },
  );
});

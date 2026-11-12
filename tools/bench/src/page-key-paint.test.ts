import assert from "node:assert/strict";
import { test } from "node:test";

import { alignedKeyMs } from "./page-key-paint.ts";

test("a frame that began before the key does not count twice", () => {
  /* frame 100, key 105, render done 108 (3 ms), paint 120 */
  assert.equal(alignedKeyMs(3, { frameStart: 100, end: 120 }, 108), 15);
});

test("a later frame counts from its own start", () => {
  assert.equal(alignedKeyMs(3, { frameStart: 116, end: 120 }, 108), 7);
});

test("without a render stamp it keeps the old formula", () => {
  assert.equal(alignedKeyMs(3, { frameStart: 100, end: 120 }), 23);
});

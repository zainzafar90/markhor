import assert from "node:assert/strict";
import { test } from "node:test";

import {
  FALLBACK_LINE_HEIGHT,
  hitScrollIndex,
  parseLineHeight,
  shouldVirtualise,
} from "./file-virtual-math.ts";

test("20 000 lines stay chunked; one more switches to the virtualizer", () => {
  assert.equal(shouldVirtualise(300), false);
  assert.equal(shouldVirtualise(20_000), false);
  assert.equal(shouldVirtualise(20_001), true);
});

test("the scroll index is the middle of the hit, clamped to the file", () => {
  assert.equal(hitScrollIndex({ first: 10, last: 10 }, 5_000), 10);
  assert.equal(hitScrollIndex({ first: 10, last: 20 }, 5_000), 15);
  assert.equal(hitScrollIndex({ first: 4_990, last: 9_000 }, 5_000), 4_999);
});

test("line height reads px and falls back on normal", () => {
  assert.equal(parseLineHeight("19.375px"), 19.375);
  assert.equal(parseLineHeight("normal"), FALLBACK_LINE_HEIGHT);
  assert.equal(parseLineHeight("0px"), FALLBACK_LINE_HEIGHT);
});

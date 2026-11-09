import assert from "node:assert/strict";
import { test } from "node:test";

import {
  FIRST_BLOCKS,
  STEP_BLOCKS,
  firstRevealed,
  hasHidden,
  nextRevealed,
} from "./markdown-window.ts";

test("a finished reply starts with a short window and a streaming one stays whole", () => {
  assert.equal(firstRevealed(false), FIRST_BLOCKS);
  assert.equal(firstRevealed(true), Number.POSITIVE_INFINITY);
  assert.equal(hasHidden(firstRevealed(true), 5_000), false);
});

test("the window grows one step at a time and stops at the total", () => {
  assert.equal(nextRevealed(FIRST_BLOCKS, 500), FIRST_BLOCKS + STEP_BLOCKS);
  assert.equal(nextRevealed(FIRST_BLOCKS, FIRST_BLOCKS + 5), FIRST_BLOCKS + 5);
  assert.equal(nextRevealed(40, 40), 40);
});

test("a short reply has nothing hidden", () => {
  assert.equal(hasHidden(FIRST_BLOCKS, FIRST_BLOCKS), false);
  assert.equal(hasHidden(FIRST_BLOCKS, FIRST_BLOCKS + 1), true);
});

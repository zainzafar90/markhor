import assert from "node:assert/strict";
import { test } from "node:test";

import { optionMove, tabStop } from "./onboarding-option-keys.ts";

test("right and left step through the grid", () => {
  assert.equal(optionMove("ArrowRight", 1, 4), 2);
  assert.equal(optionMove("ArrowLeft", 2, 4), 1);
});

test("the grid wraps at both ends, so a held key never gets stuck", () => {
  assert.equal(optionMove("ArrowRight", 3, 4), 0);
  assert.equal(optionMove("ArrowLeft", 0, 4), 3);
});

test("home and end jump to the first and last option", () => {
  assert.equal(optionMove("Home", 2, 4), 0);
  assert.equal(optionMove("End", 0, 3), 2);
});

test("other keys are not ours, so Enter and Escape keep their own meaning", () => {
  assert.equal(optionMove("Enter", 0, 4), null);
  assert.equal(optionMove("Escape", 0, 4), null);
  assert.equal(optionMove("a", 0, 4), null);
});

test("an empty grid moves nowhere", () => {
  assert.equal(optionMove("ArrowRight", 0, 0), null);
});

test("the chosen option is the one tab stop, the first when none is chosen", () => {
  assert.equal(tabStop(2, 2), true);
  assert.equal(tabStop(2, 0), false);
  assert.equal(tabStop(-1, 0), true);
  assert.equal(tabStop(-1, 1), false);
});

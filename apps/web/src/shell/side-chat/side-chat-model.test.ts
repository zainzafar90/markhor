import assert from "node:assert/strict";
import { test } from "node:test";

import { shownSide, sideChoice } from "./side-chat-model.ts";

test("the open chat cannot be chosen as the side chat", () => {
  assert.equal(sideChoice("a", "a"), null);
  assert.equal(sideChoice("a", "b"), "b");
  assert.equal(sideChoice(null, "b"), "b");
});

test("the side chat hides when it becomes the open chat", () => {
  assert.equal(shownSide("b", "a", true), "b");
  assert.equal(shownSide("b", "b", true), null);
  assert.equal(shownSide(null, "a", true), null);
});

test("the side chat is hidden below desktop widths", () => {
  assert.equal(shownSide("b", "a", false), null);
});

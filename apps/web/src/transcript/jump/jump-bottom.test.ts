import assert from "node:assert/strict";
import { test } from "node:test";

import { jumpGlyph, jumpLabel, showJumpToBottom } from "./jump-bottom.ts";

const view = { scrollHeight: 3000, clientHeight: 600 };

test("hidden at the bottom and within a third of a view", () => {
  assert.equal(showJumpToBottom({ ...view, scrollTop: 2400 }), false);
  assert.equal(showJumpToBottom({ ...view, scrollTop: 2250 }), false);
});

test("shown once scrolled up by more than a third of a view", () => {
  assert.equal(showJumpToBottom({ ...view, scrollTop: 2150 }), true);
  assert.equal(showJumpToBottom({ ...view, scrollTop: 0 }), true);
});

test("hidden when nothing can scroll or the view has no height", () => {
  assert.equal(showJumpToBottom({ scrollHeight: 500, clientHeight: 600, scrollTop: 0 }), false);
  assert.equal(showJumpToBottom({ scrollHeight: 500, clientHeight: 0, scrollTop: 0 }), false);
});

test("dots while working, an arrow when idle", () => {
  assert.equal(jumpGlyph(true), "dots");
  assert.equal(jumpGlyph(false), "arrow");
});

test("the name adds the working state", () => {
  assert.equal(jumpLabel(false), "Jump to bottom");
  assert.equal(jumpLabel(true), "Jump to bottom, agent is working");
});

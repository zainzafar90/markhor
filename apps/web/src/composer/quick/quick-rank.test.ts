import assert from "node:assert/strict";
import { test } from "node:test";

import { EMPTY_STATE, normalizeReply, rankReplies, type QuickState } from "./quick-rank.ts";

function state(partial: Partial<QuickState>): QuickState {
  return { ...EMPTY_STATE, ...partial };
}

test("no history shows the defaults", () => {
  assert.deepEqual(rankReplies(EMPTY_STATE), [
    "ping",
    "continue",
    "commit and push",
    "run the tests",
  ]);
});

test("most sent comes first, ties go to the latest", () => {
  const counts = { a: { n: 3, at: 1 }, b: { n: 3, at: 9 }, c: { n: 5, at: 0 } };

  assert.deepEqual(rankReplies(state({ counts })), ["c", "b", "a", "ping"]);
});

test("pinned come first and never repeat", () => {
  const counts = { x: { n: 9, at: 1 }, ping: { n: 1, at: 1 } };

  assert.deepEqual(rankReplies(state({ counts, pinned: ["ping"] })), [
    "ping",
    "x",
    "continue",
    "commit and push",
  ]);
});

test("hidden replies never show, defaults included", () => {
  assert.deepEqual(rankReplies(state({ hidden: ["ping"] })), [
    "continue",
    "commit and push",
    "run the tests",
  ]);
});

test("only short single lines count", () => {
  assert.equal(normalizeReply("  Ping "), "ping");
  assert.equal(normalizeReply("a\nb"), null);
  assert.equal(normalizeReply("x".repeat(33)), null);
  assert.equal(normalizeReply("   "), null);
});

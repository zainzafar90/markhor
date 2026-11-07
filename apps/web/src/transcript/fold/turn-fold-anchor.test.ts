import assert from "node:assert/strict";
import { test } from "node:test";

import type { TranscriptRow } from "../view/transcript-rows.ts";
import { foldAnchorIndex } from "./turn-fold-anchor.ts";

const FOLD = { runId: "r", ids: ["tool:r:1", "tool:r:2"], statusId: "run:r", failedTools: 0 };

const ROWS: TranscriptRow[] = [
  { kind: "block", key: "cmd:a", blockId: "cmd:a" },
  { kind: "turn", key: "turn:tool:r:1", fold: FOLD, open: false },
  { kind: "block", key: "txt:r:3", blockId: "txt:r:3" },
];

test("a reader on a row that folded away lands on the turn row", () => {
  assert.equal(foldAnchorIndex(ROWS, "tool:r:2"), 1);
  assert.equal(foldAnchorIndex(ROWS, "fold:tool:r:1"), 1);
});

test("a row that still exists needs no move", () => {
  assert.equal(foldAnchorIndex(ROWS, "txt:r:3"), -1);
  assert.equal(foldAnchorIndex(ROWS, "turn:tool:r:1"), -1);
});

test("a row that is gone for another reason needs no move", () => {
  assert.equal(foldAnchorIndex(ROWS, "tool:other:9"), -1);
});

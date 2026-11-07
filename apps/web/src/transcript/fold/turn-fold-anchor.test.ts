import assert from "node:assert/strict";
import { test } from "node:test";

import type { TranscriptRow } from "../view/transcript-rows.ts";
import { foldAnchorIndex, turnSignature } from "./turn-fold-anchor.ts";

const FOLD = { runId: "r", ids: ["tool:r:1", "tool:r:2"], statusId: "run:r" };

const ROWS: TranscriptRow[] = [
  { kind: "block", key: "cmd:a", blockId: "cmd:a" },
  { kind: "turn", key: "turn:tool:r:1", fold: FOLD, open: false },
  { kind: "block", key: "txt:r:3", blockId: "txt:r:3" },
];

test("a reader on a row that folded away lands on the turn row", () => {
  assert.equal(foldAnchorIndex(ROWS, "tool:r:2"), 1);
  assert.equal(foldAnchorIndex(ROWS, "fold:tool:r:1"), 1);
});

test("a row that survives is found, so its offset is kept too", () => {
  assert.equal(foldAnchorIndex(ROWS, "txt:r:3"), 2);
  assert.equal(foldAnchorIndex(ROWS, "turn:tool:r:1"), 1);
});

test("the signature changes only when a turn opens or closes", () => {
  const open: TranscriptRow[] = [{ ...(ROWS[1] as TranscriptRow & { kind: "turn" }), open: true }];

  assert.notEqual(turnSignature(ROWS), turnSignature(open));
  assert.equal(turnSignature(ROWS), turnSignature(ROWS.toReversed()));
});

test("a row that is gone for another reason needs no move", () => {
  assert.equal(foldAnchorIndex(ROWS, "tool:other:9"), -1);
});

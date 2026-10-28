import assert from "node:assert/strict";
import { test } from "node:test";

import { MAIN_CHUNK_LIMIT_BYTES, mainChunkGate } from "./bench-gates-main-chunk.ts";

test("a main chunk at the ceiling passes and one byte over fails", () => {
  assert.equal(mainChunkGate(MAIN_CHUNK_LIMIT_BYTES).pass, true);
  assert.equal(mainChunkGate(MAIN_CHUNK_LIMIT_BYTES + 1).pass, false);
});

test("a main chunk read as empty or not finite fails, so a broken read cannot pass", () => {
  assert.equal(mainChunkGate(0).pass, false);
  assert.equal(mainChunkGate(Number.NaN).pass, false);
});

test("the row names its limit and its measure in KiB", () => {
  const gate = mainChunkGate(200 * 1024);

  assert.match(gate.target, /^≤ \d+\.\d KiB$/);
  assert.equal(gate.measured, "200.0 KiB");
});

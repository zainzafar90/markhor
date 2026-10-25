import assert from "node:assert/strict";
import { test } from "node:test";

import {
  chunksAfterChange,
  nextEmaMs,
  stepChunks,
  veilDurationMs,
  veilOpacity,
  veilStep,
} from "./stream-veil-math.ts";

test("fade length follows the stream's cadence within 120 to 400 ms, like Zeron's veil", () => {
  assert.equal(veilDurationMs(10), 120);
  assert.equal(veilDurationMs(100), 300);
  assert.equal(veilDurationMs(1_000), 400);
  assert.equal(nextEmaMs(160, 5_000), 160 * 0.7 + 1_000 * 0.3);
});

test("appended text becomes one new chunk and shown text is never re-veiled", () => {
  const chunks = chunksAfterChange([], "Hello", "Hello world", 200);

  assert.deepEqual(chunks, [{ start: 5, end: 11, durationMs: 200, progress: 0 }]);
});

test("a rewrite keeps fades on the shared prefix and veils only the new tail", () => {
  const before = [
    { start: 0, end: 4, durationMs: 200, progress: 0.5 },
    { start: 4, end: 9, durationMs: 200, progress: 0.2 },
  ];
  const chunks = chunksAfterChange(before, "abc**bold", "abcbold!", 200);

  assert.deepEqual(chunks, [
    { start: 0, end: 3, durationMs: 200, progress: 0.5 },
    { start: 3, end: 8, durationMs: 200, progress: 0 },
  ]);
});

test("chunks finish and drop out, so the painter can stop", () => {
  const chunk = { start: 0, end: 4, durationMs: 100, progress: 0 };

  assert.equal(stepChunks([chunk], 60).length, 1);
  assert.equal(stepChunks([chunk], 100).length, 0);
});

test("opacity rises from hidden to shown and maps onto the alpha steps", () => {
  assert.equal(veilOpacity(0), 0);
  assert.equal(veilOpacity(1), 1);
  assert.equal(veilStep(0, 8), 0);
  assert.equal(veilStep(0.99, 8), 7);
});

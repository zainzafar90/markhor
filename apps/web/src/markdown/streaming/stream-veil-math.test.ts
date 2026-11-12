import assert from "node:assert/strict";
import { test } from "node:test";

import {
  advanceChunk,
  chunksAfterChange,
  commonPrefix,
  nextEmaMs,
  veilDurationMs,
  veilFrameDue,
  veilOpacity,
  veilStep,
} from "./stream-veil-math.ts";

test("fade length follows the stream's cadence within 120 to 400 ms", () => {
  assert.equal(veilDurationMs(10), 120);
  assert.equal(veilDurationMs(100), 300);
  assert.equal(veilDurationMs(1_000), 400);
  assert.equal(nextEmaMs(160, 5_000), 160 * 0.7 + 1_000 * 0.3);
});

test("appended text becomes one new chunk and shown text is never re-veiled", () => {
  const chunks = chunksAfterChange([], commonPrefix("Hello", "Hello world"), 11, 200, 7);

  assert.deepEqual(chunks, [{ start: 5, end: 11, durationMs: 200, progress: 0, at: 7 }]);
});

test("a rewrite keeps fades on the shared prefix and veils only the new tail", () => {
  const before = [
    { start: 0, end: 4, durationMs: 200, progress: 0.5, at: 1 },
    { start: 4, end: 9, durationMs: 200, progress: 0.2, at: 1 },
  ];
  const chunks = chunksAfterChange(before, commonPrefix("abc**bold", "abcbold!"), 8, 200, 5);

  assert.deepEqual(chunks, [
    { start: 0, end: 3, durationMs: 200, progress: 0.5, at: 1 },
    { start: 3, end: 8, durationMs: 200, progress: 0, at: 5 },
  ]);
});

test("a chunk that lands between frames advances from its own arrival, not the last frame", () => {
  const chunk = { start: 0, end: 4, durationMs: 100, progress: 0, at: 99 };

  assert.equal(advanceChunk(chunk, 100, 1).progress, 0.01);
  assert.equal(advanceChunk(chunk, 199, 1).progress, 1);
  assert.equal(advanceChunk(chunk, 100, 1).at, 100);
});

test("opacity rises from hidden to shown and maps onto the alpha steps", () => {
  assert.equal(veilOpacity(0), 0);
  assert.equal(veilOpacity(1), 1);
  assert.equal(veilStep(0, 8), 0);
  assert.equal(veilStep(0.99, 8), 7);
});

test("fades step at most every 30 ms, whatever the display's frame rate", () => {
  assert.equal(veilFrameDue(1_000, null), true);
  assert.equal(veilFrameDue(1_016, 1_000), false);
  assert.equal(veilFrameDue(1_033, 1_000), true);
  assert.equal(veilFrameDue(1_025, 1_000), false);
});

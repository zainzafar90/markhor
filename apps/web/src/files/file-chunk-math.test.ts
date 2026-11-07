import assert from "node:assert/strict";
import { test } from "node:test";

import { CHUNK_LINES, chunkCount, chunkHasHit, chunkSegments } from "./file-chunk-math.ts";

test("chunks cover every line once, the last one short", () => {
  assert.equal(chunkCount(1), 1);
  assert.equal(chunkCount(CHUNK_LINES), 1);
  assert.equal(chunkCount(CHUNK_LINES + 1), 2);
  assert.deepEqual(chunkSegments(1, 150, null), [{ from: 100, to: 150, hit: false }]);
});

test("a chunk without the hit is one plain segment", () => {
  assert.deepEqual(chunkSegments(0, 300, { first: 250, last: 260 }), [
    { from: 0, to: 100, hit: false },
  ]);
});

test("a hit inside a chunk splits it into before, hit and after", () => {
  assert.deepEqual(chunkSegments(0, 300, { first: 10, last: 12 }), [
    { from: 0, to: 10, hit: false },
    { from: 10, to: 13, hit: true },
    { from: 13, to: 100, hit: false },
  ]);
});

test("a hit across chunks is cut at each chunk edge", () => {
  const range = { first: 95, last: 105 };

  assert.deepEqual(chunkSegments(0, 300, range), [
    { from: 0, to: 95, hit: false },
    { from: 95, to: 100, hit: true },
  ]);
  assert.deepEqual(chunkSegments(1, 300, range), [
    { from: 100, to: 106, hit: true },
    { from: 106, to: 200, hit: false },
  ]);
  assert.equal(chunkHasHit(1, range), true);
  assert.equal(chunkHasHit(2, range), false);
});

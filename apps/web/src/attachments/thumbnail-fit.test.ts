import assert from "node:assert/strict";
import { test } from "node:test";

import { MAX_THUMBNAIL_BYTES } from "../contract/workspace/attachment-contract.ts";
import { fitThumbnail, thumbnailSize } from "./thumbnail-fit.ts";

test("thumbnails keep the aspect ratio with the longest side at most 320 px", () => {
  assert.deepEqual(thumbnailSize({ width: 4032, height: 3024 }), { width: 320, height: 240 });
  assert.deepEqual(thumbnailSize({ width: 900, height: 1440 }), { width: 200, height: 320 });
  assert.deepEqual(thumbnailSize({ width: 100, height: 50 }), { width: 100, height: 50 });
  assert.deepEqual(thumbnailSize({ width: 10_000, height: 1 }), { width: 320, height: 1 });
});

test("quality drops until the thumbnail fits in 30 KiB", async () => {
  const tried: number[] = [];
  const blob = await fitThumbnail(async (quality) => {
    tried.push(quality);
    return new Blob([new Uint8Array(Math.round(quality * 60_000))]);
  });

  assert.ok(blob !== null && blob.size <= MAX_THUMBNAIL_BYTES);
  assert.ok(tried.length > 1);
  assert.deepEqual(
    tried,
    tried.toSorted((left, right) => right - left),
  );
});

test("a thumbnail that never fits is left out rather than sent oversize", async () => {
  const blob = await fitThumbnail(async () => new Blob([new Uint8Array(MAX_THUMBNAIL_BYTES + 1)]));

  assert.equal(blob, null);
});

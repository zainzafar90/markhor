import assert from "node:assert/strict";
import { test } from "node:test";

import type { CanvasItem } from "./canvas-items.ts";
import type { TileFrame } from "./canvas-layout.ts";
import { renderPaths, STILL_LIMIT } from "./canvas-visible.ts";

function tile(path: string, kind: CanvasItem["kind"], x: number, y: number): TileFrame {
  const item = { path, name: path, kind, turn: 1, ordinal: 1, slot: 0, from: null, blockId: "b" };

  return { item, frame: { x, y, w: 100, h: 60 } };
}

const VIEW = { x: 0, y: 0, w: 400, h: 300 };

test("tiles far from the view stay placeholders", () => {
  const found = renderPaths([tile("near", "page", 10, 10), tile("far", "page", 5000, 5000)], VIEW);

  assert.deepEqual([...found], ["near"]);
});

test("half a screen past the edge still counts as near", () => {
  const found = renderPaths([tile("edge", "page", 560, 10), tile("out", "page", 700, 10)], VIEW);

  assert.deepEqual([...found], ["edge"]);
});

test("at most 24 pages render, the nearest ones", () => {
  const pages = Array.from({ length: 40 }, (_, index) => tile(`p${index}`, "page", index * 100, 0));
  const found = renderPaths(pages, { x: 0, y: 0, w: 3000, h: 300 });

  assert.equal(found.size, STILL_LIMIT);
  assert.ok(found.has("p15"));
  assert.equal(found.has("p39"), false);
});

test("images are not capped but are still near-only", () => {
  const found = renderPaths(
    [tile("i1", "image", 0, 0), tile("i2", "image", 100, 0), tile("gone", "image", 9000, 0)],
    VIEW,
  );

  assert.deepEqual([...found].toSorted(), ["i1", "i2"]);
});

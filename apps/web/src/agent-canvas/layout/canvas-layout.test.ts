import assert from "node:assert/strict";
import { test } from "node:test";

import type { ShownArtifact } from "../../agent-show/artifacts/artifacts-changed-list.ts";
import {
  canvasItemsOf,
  hasCanvas,
  NO_PLACEMENTS,
  placeItems,
  type CanvasItem,
} from "./canvas-items.ts";
import { GAP, layoutCanvas, PAD, TILE_H, TILE_W, tilesOf } from "./canvas-layout.ts";

function shown(path: string, turn: number, patch: Partial<ShownArtifact> = {}): ShownArtifact {
  const name = path.split("/").at(-1) ?? path;

  return {
    path,
    name,
    folder: "",
    kind: path.endsWith(".png") ? "image" : "file",
    size: 10,
    caption: null,
    from: `Prompt ${turn}`,
    blockId: `b-${path}`,
    ordinal: turn * 10,
    turn,
    slot: 0,
    edited: false,
    ...patch,
  };
}

function items(entries: ShownArtifact[]): CanvasItem[] {
  return placeItems(canvasItemsOf(entries), NO_PLACEMENTS).items;
}

test("a canvas needs at least two tiles", () => {
  assert.equal(hasCanvas([]), false);
  assert.equal(hasCanvas(items([shown("a.html", 1)])), false);
  assert.equal(hasCanvas(items([shown("a.html", 1), shown("b.png", 1)])), true);
});

test("only pages and images become tiles", () => {
  const found = canvasItemsOf([shown("a.html", 1), shown("b.png", 1), shown("c.css", 1)]);

  assert.deepEqual(
    found.map((item) => [item.path, item.kind]),
    [
      ["a.html", "page"],
      ["b.png", "image"],
    ],
  );
});

test("each turn that showed something is a row, oldest first", () => {
  const layout = layoutCanvas(
    items([shown("c.html", 3), shown("a.html", 1), shown("b.html", 1, { slot: 1 })]),
  );

  assert.deepEqual(
    layout.rows.map((row) => [row.turn, row.label, row.tiles.map((tile) => tile.item.path)]),
    [
      [1, "Prompt 1", ["a.html", "b.html"]],
      [3, "Prompt 3", ["c.html"]],
    ],
  );
});

test("tiles have fixed frames that do not depend on content", () => {
  const [first, second] = tilesOf(
    layoutCanvas(items([shown("a.html", 1), shown("b.png", 1, { slot: 1 })])),
  );

  assert.deepEqual(first?.frame.w, TILE_W);
  assert.deepEqual([first?.frame.h, second?.frame.h], [TILE_H, TILE_H]);
  assert.equal(second?.frame.x, PAD + TILE_W + GAP);
  assert.equal(first?.frame.y, second?.frame.y);
});

test("a turn with no prompt reads as Turn 1", () => {
  const layout = layoutCanvas(items([shown("a.html", 0, { from: null })]));

  assert.equal(layout.rows[0]?.label, "Turn 1");
});

test("board size follows the widest row and the row count", () => {
  const layout = layoutCanvas(
    items([shown("a.html", 1), shown("b.html", 1, { slot: 1 }), shown("c.html", 2)]),
  );

  assert.equal(layout.width, 2 * PAD + 2 * TILE_W + GAP);
  assert.ok(layout.height > 2 * PAD);
  assert.deepEqual(layoutCanvas([]), { rows: [], width: 0, height: 0 });
});

test("a new item lands at the end of its row and moves nothing", () => {
  const first = placeItems(canvasItemsOf([shown("a.html", 1), shown("b.html", 2)]), NO_PLACEMENTS);
  const before = tilesOf(layoutCanvas(first.items));
  const next = placeItems(
    canvasItemsOf([
      shown("a.html", 1),
      shown("b.html", 2),
      shown("c.png", 2, { ordinal: 30, slot: 0 }),
    ]),
    first.memory,
  );
  const after = tilesOf(layoutCanvas(next.items));

  assert.deepEqual(
    before.map((tile) => tile.frame),
    after.slice(0, 2).map((tile) => tile.frame),
  );
  assert.equal(after[2]?.item.path, "c.png");
});

test("a path shown again keeps its tile and gets the new card", () => {
  const first = placeItems(canvasItemsOf([shown("a.html", 1), shown("b.html", 2)]), NO_PLACEMENTS);
  const again = shown("a.html", 3, { blockId: "later", ordinal: 40 });
  const next = placeItems(canvasItemsOf([again, shown("b.html", 2)]), first.memory);

  assert.deepEqual(
    next.items.map((item) => [item.path, item.turn, item.blockId]),
    [
      ["a.html", 1, "later"],
      ["b.html", 2, "b-b.html"],
    ],
  );
});

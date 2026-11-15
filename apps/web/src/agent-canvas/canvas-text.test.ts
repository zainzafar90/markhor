import assert from "node:assert/strict";
import { test } from "node:test";

import { rowLabel, tileLabel, zoomText } from "./canvas-text.ts";
import type { CanvasItem } from "./layout/canvas-items.ts";

const page: CanvasItem = {
  path: "a.html",
  name: "a.html",
  kind: "page",
  turn: 2,
  ordinal: 1,
  slot: 0,
  from: null,
  blockId: "b",
};

test("a tile reads title, kind and turn", () => {
  assert.equal(tileLabel(page, "Pulse counter", false), "Pulse counter, page, turn 2");
  assert.equal(
    tileLabel({ ...page, kind: "image", turn: 0 }, "hero.png", true),
    "hero.png, image, turn 1, not available",
  );
});

test("a row names its turn and opening words", () => {
  assert.equal(rowLabel(3, "Build a chart"), "Turn 3: Build a chart");
});

test("zoom reads as a whole percent", () => {
  assert.equal(zoomText(0.25), "25%");
  assert.equal(zoomText(1.2549), "125%");
});

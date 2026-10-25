import assert from "node:assert/strict";
import { test } from "node:test";

import { placeNear } from "./placement.ts";
import { rovingIndex, typeaheadIndex } from "./roving-keys.ts";

const viewport = { width: 800, height: 600 };

test("places below, flips above when the bottom is short", () => {
  const size = { width: 100, height: 80 };

  assert.deepEqual(
    placeNear({ left: 10, top: 10, width: 40, height: 20 }, size, viewport, { align: "start" }),
    { left: 10, top: 34, side: "below" },
  );
  assert.equal(
    placeNear({ left: 10, top: 560, width: 40, height: 20 }, size, viewport, { align: "start" })
      .side,
    "above",
  );
});

test("clamps inside the viewport margin", () => {
  const placed = placeNear(
    { left: 780, top: 10, width: 20, height: 20 },
    { width: 200, height: 40 },
    viewport,
    { align: "start" },
  );

  assert.equal(placed.left, 800 - 200 - 8);
});

test("roving keys wrap and skip disabled items", () => {
  const off = [false, true, false, false];

  assert.equal(rovingIndex("ArrowDown", 0, off), 2);
  assert.equal(rovingIndex("ArrowUp", 0, off), 3);
  assert.equal(rovingIndex("ArrowRight", 3, off), 0);
  assert.equal(rovingIndex("Home", 3, [true, false]), 1);
  assert.equal(rovingIndex("End", 0, [false, true]), 0);
  assert.equal(rovingIndex("ArrowDown", 0, [true, true]), 0);
});

test("typeahead finds the next label by first letter", () => {
  const labels = ["Rename", "Archive", "Restore"];

  assert.equal(typeaheadIndex("r", 0, labels), 2);
  assert.equal(typeaheadIndex("R", 2, labels), 0);
  assert.equal(typeaheadIndex("z", 0, labels), -1);
  assert.equal(typeaheadIndex("Enter", 0, labels), -1);
});

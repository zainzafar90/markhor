import assert from "node:assert/strict";
import { test } from "node:test";

import { GOAT, goatLevel, parseGoat, placeGoat } from "./field-goat.ts";

test("art rows parse to one hex level per cell", () => {
  const art = parseGoat(["0f", "a1"]);

  assert.equal(art.cols, 2);
  assert.equal(art.rows, 2);
  assert.deepEqual([...art.levels], [0, 15, 10, 1]);
});

test("art with no rows, ragged rows or a bad cell is refused", () => {
  assert.throws(() => parseGoat([]), /no rows/);
  assert.throws(() => parseGoat(["00", "0"]), /row 1/);
  assert.throws(() => parseGoat(["0g"]), /bad cell/);
});

test("the shipped art is a clean grid with lit and empty cells", () => {
  assert.ok(GOAT.cols >= 56 && GOAT.cols <= 72);
  assert.ok(GOAT.levels.some((level) => level === 0));
  assert.ok(GOAT.levels.some((level) => level === 15));
});

test("placing fits the art inside the slot and centres it", () => {
  const goat = placeGoat(GOAT, { col: 10, row: 4, cols: 40, rows: 60 });

  assert.ok(goat);
  assert.ok(goat.cols <= 40 && goat.rows <= 60);
  assert.equal(goat.col, 10 + Math.floor((40 - goat.cols) / 2));
  assert.equal(goatLevel(goat, goat.col - 1, goat.row), 0);
  assert.ok(goat.levels.some((level) => level > 0));
});

test("a slot too small for one cell places nothing", () => {
  assert.equal(placeGoat(GOAT, { col: 0, row: 0, cols: 0, rows: 5 }), null);
});

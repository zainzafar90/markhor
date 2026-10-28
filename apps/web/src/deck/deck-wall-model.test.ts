import assert from "node:assert/strict";
import { test } from "node:test";

import { moveWall, wallSlots } from "./deck-wall-model.ts";

test("arrows move across and down the grid", () => {
  assert.equal(moveWall(0, "ArrowRight", 6), 1);
  assert.equal(moveWall(1, "ArrowLeft", 6), 0);
  assert.equal(moveWall(1, "ArrowDown", 6), 4);
  assert.equal(moveWall(4, "ArrowUp", 6), 1);
});

test("the grid edges and empty slots hold the selection", () => {
  assert.equal(moveWall(0, "ArrowLeft", 6), 0);
  assert.equal(moveWall(0, "ArrowUp", 6), 0);
  assert.equal(moveWall(5, "ArrowRight", 6), 5);
  assert.equal(moveWall(1, "ArrowDown", 3), 1);
  assert.equal(moveWall(2, "ArrowRight", 6), 2);
  assert.equal(moveWall(3, "ArrowLeft", 6), 3);
});

test("slots fill whole rows and never hide a card", () => {
  assert.equal(wallSlots(2), 6);
  assert.equal(wallSlots(7), 9);
  assert.equal(wallSlots(0), 6);
});

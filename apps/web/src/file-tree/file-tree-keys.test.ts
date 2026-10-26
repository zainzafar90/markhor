import assert from "node:assert/strict";
import { test } from "node:test";

import { buildFileTree } from "./file-tree-build.ts";
import { treeKey } from "./file-tree-keys.ts";
import { visibleRows } from "./file-tree-rows.ts";

const TREE = buildFileTree(["a/b.ts", "a/c/d.ts", "z.ts"]);
const CLOSED = visibleRows(TREE, new Set());
const OPEN = new Set(["a"]);
const ROWS = visibleRows(TREE, OPEN);

test("down and up move one row and stop at the ends", () => {
  assert.deepEqual(treeKey(ROWS, 0, "ArrowDown", OPEN), { kind: "move", index: 1 });
  assert.deepEqual(treeKey(ROWS, 0, "ArrowUp", OPEN), { kind: "move", index: 0 });
  assert.deepEqual(treeKey(ROWS, ROWS.length - 1, "ArrowDown", OPEN), {
    kind: "move",
    index: ROWS.length - 1,
  });
});

test("home and end jump to the first and last row", () => {
  assert.deepEqual(treeKey(ROWS, 2, "Home", OPEN), { kind: "move", index: 0 });
  assert.deepEqual(treeKey(ROWS, 0, "End", OPEN), { kind: "move", index: ROWS.length - 1 });
});

test("right opens a closed folder, then steps into it", () => {
  assert.deepEqual(treeKey(CLOSED, 0, "ArrowRight", new Set()), { kind: "toggle", path: "a" });
  assert.deepEqual(treeKey(ROWS, 0, "ArrowRight", OPEN), { kind: "move", index: 1 });
});

test("left closes an open folder, else goes to the parent folder", () => {
  assert.deepEqual(treeKey(ROWS, 0, "ArrowLeft", OPEN), { kind: "toggle", path: "a" });
  assert.deepEqual(treeKey(ROWS, 2, "ArrowLeft", OPEN), { kind: "move", index: 0 });
});

test("enter opens a file and toggles a folder", () => {
  assert.deepEqual(treeKey(ROWS, 0, "Enter", OPEN), { kind: "toggle", path: "a" });
  assert.deepEqual(treeKey(ROWS, 2, "Enter", OPEN), { kind: "open", path: "a/b.ts" });
});

test("a key the tree does not use is ignored", () => {
  assert.deepEqual(treeKey(ROWS, 0, "x", OPEN), { kind: "none" });
  assert.deepEqual(treeKey([], 0, "ArrowDown", OPEN), { kind: "none" });
});

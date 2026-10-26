import assert from "node:assert/strict";
import { test } from "node:test";

import { buildFileTree } from "./file-tree-build.ts";
import { folderChain, matchRows } from "./file-tree-rows.ts";

const TREE = buildFileTree(["a/b/c.ts", "a/b/d.ts", "a/e.ts", "z/f.ts", "top.ts"]);

test("matches show under their folders, which open by themselves", () => {
  const rows = matchRows(TREE, new Set(["a/b/c.ts", "top.ts"]));

  assert.deepEqual(
    rows.map((node) => node.path),
    ["a", "a/b", "a/b/c.ts", "top.ts"],
  );
});

test("folders without a match are left out of a filtered tree", () => {
  const rows = matchRows(TREE, new Set(["z/f.ts"]));

  assert.deepEqual(
    rows.map((node) => node.path),
    ["z", "z/f.ts"],
  );
});

test("no matches means no rows", () => {
  assert.deepEqual(matchRows(TREE, new Set()), []);
});

test("a file's folder chain runs from the outermost folder in", () => {
  assert.deepEqual(folderChain("a/b/c.ts"), ["a", "a/b"]);
  assert.deepEqual(folderChain("top.ts"), []);
});

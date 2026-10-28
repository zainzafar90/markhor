import assert from "node:assert/strict";
import { test } from "node:test";

import { buildFileTree } from "./file-tree-build.ts";
import { compactFileTree } from "./file-tree-compact.ts";
import { visibleRows } from "./file-tree-rows.ts";

test("single-folder chains collapse without losing the target path", () => {
  const tree = compactFileTree(buildFileTree(["src/deep/domain/a.ts", "src/deep/domain/b.ts"]));
  const folder = tree.root.children[0];

  assert.equal(folder?.name, "src/deep/domain");
  assert.equal(folder?.path, "src/deep/domain");
  assert.equal(folder?.depth, 0);
  assert.deepEqual(
    visibleRows(tree, new Set(["src/deep/domain"])).map((node) => node.depth),
    [0, 1, 1],
  );
});

test("a folder with its own file never merges into its child", () => {
  const tree = compactFileTree(buildFileTree(["src/top.ts", "src/deep/domain/a.ts"]));
  const src = tree.root.children[0];

  assert.equal(src?.name, "src");
  assert.equal(src?.children[0]?.name, "deep/domain");
  assert.equal(src?.children[0]?.path, "src/deep/domain");
});

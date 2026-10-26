import assert from "node:assert/strict";
import { test } from "node:test";

import { buildFileTree } from "./file-tree-build.ts";
import { visibleRows } from "./file-tree-rows.ts";

const PATHS = [
  "README.md",
  "src/Zed.ts",
  "src/alpha.ts",
  "src/lib/b.ts",
  "docs/guide.md",
  ".gitignore",
  "Makefile",
];

function names(open: readonly string[]): string[] {
  const rows = visibleRows(buildFileTree(PATHS), new Set(open));

  return rows.map(
    (node) => `${"  ".repeat(node.depth)}${node.name}${node.kind === "dir" ? "/" : ""}`,
  );
}

test("folders come first, then files, each sorted without regard to case", () => {
  assert.deepEqual(names([]), ["docs/", "src/", ".gitignore", "Makefile", "README.md"]);
});

test("an open folder lists its children under it, folders first", () => {
  assert.deepEqual(names(["src"]), [
    "docs/",
    "src/",
    "  lib/",
    "  alpha.ts",
    "  Zed.ts",
    ".gitignore",
    "Makefile",
    "README.md",
  ]);
});

test("a folder inside a closed folder stays hidden even if it is marked open", () => {
  assert.deepEqual(names(["src/lib"]), names([]));
});

test("a folder has the path of its own and a file keeps the listed string", () => {
  const tree = buildFileTree(PATHS);
  const src = tree.root.children.find((node) => node.name === "src");
  const lib = src?.children.find((node) => node.name === "lib");

  assert.equal(src?.path, "src");
  assert.equal(lib?.path, "src/lib");
  assert.equal(lib?.children[0]?.path, "src/lib/b.ts");
  assert.deepEqual([tree.files, tree.dirs], [7, 3]);
});

test("names that differ only by case keep a stable order", () => {
  const tree = buildFileTree(["b", "B", "a"]);

  assert.deepEqual(
    tree.root.children.map((node) => node.name),
    ["a", "B", "b"],
  );
});

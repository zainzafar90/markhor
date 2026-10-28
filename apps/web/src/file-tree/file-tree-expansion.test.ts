import assert from "node:assert/strict";
import { test } from "node:test";

import { buildFileTree } from "./file-tree-build.ts";
import { compactFileTree } from "./file-tree-compact.ts";
import { readExpanded, saveExpanded } from "./file-tree-expanded.ts";
import { remapExpanded } from "./file-tree-expansion.ts";
import { visibleRows } from "./file-tree-rows.ts";

function storage(): Storage {
  const entries = new Map<string, string>();

  return {
    get length() {
      return entries.size;
    },
    clear: () => entries.clear(),
    getItem: (key) => entries.get(key) ?? null,
    key: (index) => [...entries.keys()][index] ?? null,
    removeItem: (key) => void entries.delete(key),
    setItem: (key, value) => void entries.set(key, value),
  };
}

test("saved expanded parent opens its compacted folder chain", () => {
  const saved = storage();
  const tree = compactFileTree(buildFileTree(["src/deep/a.ts"]));

  saveExpanded(saved, "chat", new Set(["src"]));

  assert.deepEqual(
    visibleRows(tree, readExpanded(saved, "chat", tree)).map((row) => row.path),
    ["src/deep", "src/deep/a.ts"],
  );
});

test("current expansion survives a listing compacting a longer chain", () => {
  const before = compactFileTree(buildFileTree(["src/top.ts", "src/deep/a.ts"]));
  const after = compactFileTree(buildFileTree(["src/deep/a.ts"]));
  const current = remapExpanded(before, new Set(["src"]));

  assert.ok(remapExpanded(after, current).has("src/deep"));
});

test("expanded compact chain preserves its parent when listing splits it", () => {
  const saved = storage();
  const before = compactFileTree(buildFileTree(["src/deep/a.ts"]));
  const after = compactFileTree(buildFileTree(["src/top.ts", "src/deep/a.ts"]));

  saveExpanded(saved, "chat", new Set(["src/deep"]));
  const current = readExpanded(saved, "chat", before);

  saveExpanded(saved, "chat", current);

  assert.ok(readExpanded(saved, "chat", after).has("src"));
});

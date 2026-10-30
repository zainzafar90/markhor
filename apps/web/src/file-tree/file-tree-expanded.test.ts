import assert from "node:assert/strict";
import { test } from "node:test";

import { buildFileTree } from "./file-tree-build.ts";
import { MAX_STORED, readExpanded, saveExpanded } from "./file-tree-expanded.ts";

function memory(initial: Record<string, string> = {}): Storage {
  const map = new Map(Object.entries(initial));

  return {
    get length() {
      return map.size;
    },
    clear: () => map.clear(),
    getItem: (key) => map.get(key) ?? null,
    key: (index) => [...map.keys()][index] ?? null,
    removeItem: (key) => void map.delete(key),
    setItem: (key, value) => void map.set(key, value),
  };
}

const TREE = buildFileTree(["src/a.ts", "src/lib/b.ts", "docs/c.md"]);

test("open folders come back for the same chat after a reload", () => {
  const storage = memory();

  saveExpanded(storage, "env:chat", new Set(["src", "src/lib"]));

  assert.deepEqual([...readExpanded(storage, "env:chat", TREE)].toSorted(), ["src", "src/lib"]);
});

test("another chat has its own open folders", () => {
  const storage = memory();

  saveExpanded(storage, "env:one", new Set(["src"]));

  assert.equal(readExpanded(storage, "env:two", TREE).size, 0);
});

test("a folder that no longer exists is dropped when read", () => {
  const storage = memory();

  saveExpanded(storage, "k", new Set(["src", "gone/deep"]));

  assert.deepEqual([...readExpanded(storage, "k", TREE)], ["src"]);
});

test("damaged storage reads as nothing open instead of throwing", () => {
  assert.equal(readExpanded(memory({ "markhor.file-tree.k": "{not json" }), "k", TREE).size, 0);
  assert.equal(readExpanded(memory({ "markhor.file-tree.k": '{"a":1}' }), "k", TREE).size, 0);
});

test("no storage reads as nothing open and saving says it did not stick", () => {
  assert.equal(readExpanded(null, "k", TREE).size, 0);
  assert.equal(saveExpanded(null, "k", new Set(["src"])), false);
});

test("a huge open set is capped so storage stays small", () => {
  const storage = memory();
  const open = new Set(Array.from({ length: MAX_STORED + 10 }, (_, n) => `d${n}`));

  saveExpanded(storage, "k", open);

  const stored: unknown = JSON.parse(storage.getItem("markhor.file-tree.k") ?? "[]");

  assert.ok(Array.isArray(stored) && stored.length === MAX_STORED);
});

import assert from "node:assert/strict";
import { test } from "node:test";

import { treeRoots } from "./file-tree-roots.ts";

test("a chat with no reference folders has one root", () => {
  assert.deepEqual(treeRoots([]), [{ id: null, label: "This chat", readOnly: false }]);
});

test("each reference folder is a read-only root keyed by its path", () => {
  const roots = treeRoots([
    { path: "/home/z/docs", hint: "design notes" },
    { path: "/home/z/lib/", hint: null },
  ]);

  assert.deepEqual(roots.slice(1), [
    { id: "/home/z/docs", label: "design notes", readOnly: true },
    { id: "/home/z/lib/", label: "lib", readOnly: true },
  ]);
});

test("a blank hint falls back to the folder name", () => {
  assert.equal(treeRoots([{ path: "/a/b", hint: "  " }])[1]?.label, "b");
});

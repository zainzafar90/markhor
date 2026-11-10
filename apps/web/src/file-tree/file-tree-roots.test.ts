import assert from "node:assert/strict";
import { test } from "node:test";

import { treeMention, treeRoots } from "./file-tree-roots.ts";

test("a chat with no reference folders has one root", () => {
  assert.deepEqual(treeRoots([]), [{ id: null, label: "This chat", readOnly: false }]);
});

test("each reference folder is a read-only root keyed by its path", () => {
  const roots = treeRoots([
    { path: "/home/z/docs", hint: "design notes" },
    { path: "/home/z/lib/", hint: null },
  ]);

  assert.deepEqual(roots.slice(1), [
    { id: "/home/z/docs", label: "docs", readOnly: true },
    { id: "/home/z/lib/", label: "lib", readOnly: true },
  ]);
});

test("the hint describes a folder, so the label stays its name", () => {
  assert.equal(treeRoots([{ path: "/a/b", hint: "where the cards live" }])[1]?.label, "b");
});

test("a reference file mention carries its root; unknown root gives none", () => {
  assert.equal(treeMention(null, null, "a.md"), "a.md");
  assert.equal(treeMention("/home/z/docs/", "/home/z/docs", "a.md"), "/home/z/docs/a.md");
  assert.equal(treeMention(null, "/home/z/docs", "a.md"), null);
});

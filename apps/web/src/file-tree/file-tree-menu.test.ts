import assert from "node:assert/strict";
import { test } from "node:test";

import { editActions, menuActions, menuPaths } from "./file-tree-menu.ts";

test("a file offers copy, insert and open in editor", () => {
  assert.deepEqual(menuActions("file", { touch: false }), [
    "copy-path",
    "copy-relative",
    "insert",
    "editor",
  ]);
});

test("a folder cannot be opened in the editor from the tree", () => {
  assert.deepEqual(menuActions("dir", { touch: false }), ["copy-path", "copy-relative", "insert"]);
});

test("a phone has no editor to open", () => {
  assert.equal(menuActions("file", { touch: true }).includes("editor"), false);
});

test("a folder offers a new file and a file offers a rename, only when edits are on", () => {
  assert.deepEqual(editActions("dir", true), ["new-file"]);
  assert.deepEqual(editActions("file", true), ["rename"]);
  assert.deepEqual(editActions("dir", false), []);
  assert.deepEqual(editActions("file", false), []);
});

test("a path outside the chat folder is joined to its root for the absolute copy", () => {
  assert.deepEqual(menuPaths("/repo", "src/a.ts"), {
    absolute: "/repo/src/a.ts",
    relative: "src/a.ts",
  });
  assert.deepEqual(menuPaths("/repo/", "src/a.ts").absolute, "/repo/src/a.ts");
  assert.deepEqual(menuPaths(null, "src/a.ts").absolute, "src/a.ts");
});

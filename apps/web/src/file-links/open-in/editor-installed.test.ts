import assert from "node:assert/strict";
import { test } from "node:test";

import { offeredEditors, shownChoice } from "./editor-installed.ts";

test("an unknown probe offers every editor and keeps the choice", () => {
  assert.deepEqual(offeredEditors(null), ["vscode", "cursor", "zed"]);
  assert.equal(shownChoice("cursor", null), "cursor");
});

test("only installed editors are offered", () => {
  assert.deepEqual(offeredEditors(["zed"]), ["zed"]);
  assert.deepEqual(offeredEditors([]), []);
});

test("a saved choice that is still installed stays", () => {
  assert.equal(shownChoice("zed", ["cursor", "zed"]), "zed");
  assert.equal(shownChoice("none", []), "none");
});

test("a saved choice that is gone shows the first found, or none", () => {
  assert.equal(shownChoice("vscode", ["cursor", "zed"]), "cursor");
  assert.equal(shownChoice("vscode", []), "none");
});

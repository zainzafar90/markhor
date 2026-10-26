import assert from "node:assert/strict";
import { test } from "node:test";

import { isSaveKey } from "./file-editor-keys.ts";

const KEY = { key: "s", metaKey: false, ctrlKey: false, altKey: false, shiftKey: false };

test("Cmd+S and Ctrl+S save", () => {
  assert.equal(isSaveKey({ ...KEY, metaKey: true }), true);
  assert.equal(isSaveKey({ ...KEY, ctrlKey: true }), true);
  assert.equal(isSaveKey({ ...KEY, ctrlKey: true, key: "S" }), true);
});

test("a bare s, Alt+S and Shift+Cmd+S do not", () => {
  assert.equal(isSaveKey(KEY), false);
  assert.equal(isSaveKey({ ...KEY, ctrlKey: true, altKey: true }), false);
  assert.equal(isSaveKey({ ...KEY, metaKey: true, shiftKey: true }), false);
});

test("Cmd+other keys do not", () => {
  assert.equal(isSaveKey({ ...KEY, metaKey: true, key: "f" }), false);
});

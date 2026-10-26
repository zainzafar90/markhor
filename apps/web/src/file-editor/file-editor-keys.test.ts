import assert from "node:assert/strict";
import { test } from "node:test";

import { defaultBindings } from "../shortcuts/shortcut-actions.ts";
import { rebound } from "../shortcuts/shortcut-fixture.ts";
import { isSaveKey } from "./file-editor-keys.ts";

const KEY = { key: "s", metaKey: false, ctrlKey: false, altKey: false, shiftKey: false };

const MAC = defaultBindings("mac");
const OTHER = defaultBindings("other");

test("Cmd+S on a Mac and Ctrl+S elsewhere save", () => {
  assert.equal(isSaveKey({ ...KEY, metaKey: true }, MAC), true);
  assert.equal(isSaveKey({ ...KEY, ctrlKey: true }, OTHER), true);
  assert.equal(isSaveKey({ ...KEY, ctrlKey: true, key: "S" }, OTHER), true);
});

test("a bare s, Alt+S and Shift+Cmd+S do not", () => {
  assert.equal(isSaveKey(KEY, MAC), false);
  assert.equal(isSaveKey({ ...KEY, ctrlKey: true, altKey: true }, OTHER), false);
  assert.equal(isSaveKey({ ...KEY, metaKey: true, shiftKey: true }, MAC), false);
});

test("Cmd+other keys do not", () => {
  assert.equal(isSaveKey({ ...KEY, metaKey: true, key: "f" }, MAC), false);
});

test("a rebound save key saves and the old key no longer does", () => {
  const moved = rebound("mac", "editor.save", "Mod+Alt+S");

  assert.equal(isSaveKey({ ...KEY, metaKey: true, altKey: true }, moved), true);
  assert.equal(isSaveKey({ ...KEY, metaKey: true }, moved), false);
});

test("an unassigned save key saves nothing", () => {
  assert.equal(isSaveKey({ ...KEY, metaKey: true }, rebound("mac", "editor.save", null)), false);
});

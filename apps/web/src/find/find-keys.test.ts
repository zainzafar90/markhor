import assert from "node:assert/strict";
import { test } from "node:test";

import { defaultBindings } from "../shortcuts/shortcut-actions.ts";
import { rebound } from "../shortcuts/shortcut-fixture.ts";
import { isFindKey } from "./find-keys.ts";

const MAC = defaultBindings("mac");
const OTHER = defaultBindings("other");

const KEY = { key: "f", metaKey: false, ctrlKey: false, altKey: false, shiftKey: false };

test("Cmd+F on a Mac and Ctrl+F elsewhere open find", () => {
  assert.equal(isFindKey({ ...KEY, metaKey: true }, MAC), true);
  assert.equal(isFindKey({ ...KEY, key: "F", ctrlKey: true }, OTHER), true);
});

test("the other platform's modifier, Shift or Alt leave the key alone", () => {
  assert.equal(isFindKey({ ...KEY, ctrlKey: true }, MAC), false);
  assert.equal(isFindKey({ ...KEY, metaKey: true }, OTHER), false);
  assert.equal(isFindKey({ ...KEY, metaKey: true, shiftKey: true }, MAC), false);
  assert.equal(isFindKey({ ...KEY, metaKey: true, altKey: true }, MAC), false);
  assert.equal(isFindKey({ ...KEY, key: "g", metaKey: true }, MAC), false);
});

test("a rebound find key opens find and the old key no longer does", () => {
  const moved = rebound("mac", "find.chat", "Mod+G");

  assert.equal(isFindKey({ ...KEY, key: "g", metaKey: true }, moved), true);
  assert.equal(isFindKey({ ...KEY, metaKey: true }, moved), false);
});

test("an unassigned find key opens nothing", () => {
  assert.equal(isFindKey({ ...KEY, metaKey: true }, rebound("mac", "find.chat", null)), false);
});

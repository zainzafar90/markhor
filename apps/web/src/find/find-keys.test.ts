import assert from "node:assert/strict";
import { test } from "node:test";

import { isFindKey } from "./find-keys.ts";

const KEY = { key: "f", metaKey: false, ctrlKey: false, altKey: false, shiftKey: false };

test("Cmd+F on a Mac and Ctrl+F elsewhere open find", () => {
  assert.equal(isFindKey({ ...KEY, metaKey: true }, true), true);
  assert.equal(isFindKey({ ...KEY, key: "F", ctrlKey: true }, false), true);
});

test("the other platform's modifier, Shift or Alt leave the key alone", () => {
  assert.equal(isFindKey({ ...KEY, ctrlKey: true }, true), false);
  assert.equal(isFindKey({ ...KEY, metaKey: true }, false), false);
  assert.equal(isFindKey({ ...KEY, metaKey: true, shiftKey: true }, true), false);
  assert.equal(isFindKey({ ...KEY, metaKey: true, altKey: true }, true), false);
  assert.equal(isFindKey({ ...KEY, key: "g", metaKey: true }, true), false);
});

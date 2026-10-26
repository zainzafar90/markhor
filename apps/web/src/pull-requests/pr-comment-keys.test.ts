import assert from "node:assert/strict";
import { test } from "node:test";

import { prBoxKeyAction, type PrBoxKey } from "./pr-comment-keys.ts";

const KEY: PrBoxKey = {
  key: "Enter",
  shift: false,
  ctrl: false,
  meta: false,
  alt: false,
  composing: false,
};

test("Ctrl or Cmd with Enter posts, so a plain Enter can still add a line", () => {
  assert.equal(prBoxKeyAction({ ...KEY, ctrl: true }), "post");
  assert.equal(prBoxKeyAction({ ...KEY, meta: true }), "post");
  assert.equal(prBoxKeyAction(KEY), null);
});

test("Escape cancels the box", () => {
  assert.equal(prBoxKeyAction({ ...KEY, key: "Escape" }), "cancel");
});

test("a key pressed while an input method is composing is left alone", () => {
  assert.equal(prBoxKeyAction({ ...KEY, ctrl: true, composing: true }), null);
  assert.equal(prBoxKeyAction({ ...KEY, key: "Escape", composing: true }), null);
});

test("Shift or Alt with Ctrl and Enter does not post by accident", () => {
  assert.equal(prBoxKeyAction({ ...KEY, ctrl: true, shift: true }), null);
  assert.equal(prBoxKeyAction({ ...KEY, ctrl: true, alt: true }), null);
});

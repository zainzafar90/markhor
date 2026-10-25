import assert from "node:assert/strict";
import { test } from "node:test";

import { commentKeyAction, type CommentKey } from "./reply-comment-keys.ts";

function key(partial: Partial<CommentKey> & { key: string }): CommentKey {
  return { shift: false, ctrl: false, meta: false, alt: false, composing: false, ...partial };
}

test("Enter saves the comment", () => {
  assert.equal(commentKeyAction(key({ key: "Enter" })), "save");
});

test("Shift+Enter is left alone so the box gets a new line", () => {
  assert.equal(commentKeyAction(key({ key: "Enter", shift: true })), null);
});

test("Cmd+Enter and Ctrl+Enter save and send", () => {
  assert.equal(commentKeyAction(key({ key: "Enter", meta: true })), "save-send");
  assert.equal(commentKeyAction(key({ key: "Enter", ctrl: true })), "save-send");
});

test("Escape cancels", () => {
  assert.equal(commentKeyAction(key({ key: "Escape" })), "cancel");
});

test("Enter that confirms an IME candidate does not save", () => {
  assert.equal(commentKeyAction(key({ key: "Enter", composing: true })), null);
  assert.equal(commentKeyAction(key({ key: "Escape", composing: true })), null);
});

test("Alt+Enter is not a save so an odd chord cannot send by accident", () => {
  assert.equal(commentKeyAction(key({ key: "Enter", alt: true })), null);
});

import assert from "node:assert/strict";
import { test } from "node:test";

import { editKeyAction, editSendBlock } from "./message-edit-keys.ts";

const KEY = { key: "", metaKey: false, ctrlKey: false, shiftKey: false, isComposing: false };

test("escape cancels the edit", () => {
  assert.equal(editKeyAction({ ...KEY, key: "Escape" }), "cancel");
});

test("command or control with enter sends the edit", () => {
  assert.equal(editKeyAction({ ...KEY, key: "Enter", metaKey: true }), "send");
  assert.equal(editKeyAction({ ...KEY, key: "Enter", ctrlKey: true }), "send");
});

test("a plain enter stays a new line because the message may be long", () => {
  assert.equal(editKeyAction({ ...KEY, key: "Enter" }), null);
  assert.equal(editKeyAction({ ...KEY, key: "Enter", shiftKey: true }), null);
});

test("keys pressed while an input method is composing are left alone", () => {
  assert.equal(editKeyAction({ ...KEY, key: "Enter", metaKey: true, isComposing: true }), null);
  assert.equal(editKeyAction({ ...KEY, key: "Escape", isComposing: true }), null);
});

test("an empty or blank edit cannot be sent and says why", () => {
  assert.equal(editSendBlock(""), "Write a message to send");
  assert.equal(editSendBlock("  \n "), "Write a message to send");
  assert.equal(editSendBlock("fix it"), null);
});

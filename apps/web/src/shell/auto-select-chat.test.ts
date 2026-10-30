import assert from "node:assert/strict";
import { test } from "node:test";

import { autoSelectTarget } from "./auto-select-chat.ts";
import { settingsView } from "./use-main-view.ts";

test("with no chat open, the first chat opens", () => {
  assert.equal(autoSelectTarget({ kind: "chat" }, null, "chat-1"), "chat-1");
});

test("an open chat, or no chat to open, picks nothing", () => {
  assert.equal(autoSelectTarget({ kind: "chat" }, "chat-2", "chat-1"), null);
  assert.equal(autoSelectTarget({ kind: "chat" }, null, undefined), null);
});

test("a direct link to another view is not replaced by a chat", () => {
  assert.equal(autoSelectTarget(settingsView(null), null, "chat-1"), null);
  assert.equal(autoSelectTarget({ kind: "archived" }, null, "chat-1"), null);
  assert.equal(autoSelectTarget({ kind: "usage", envKey: "e" }, null, "chat-1"), null);
});

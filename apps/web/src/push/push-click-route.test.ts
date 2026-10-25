import assert from "node:assert/strict";
import { test } from "node:test";

import { chatPath, clickedChat, pickWindow } from "./push-click-route.ts";
import { FALLBACK_NOTICE, readPushNotice } from "./push-notice-read.ts";

const CHAT = "01920000-0000-7000-8000-00000000c001";

function window(name: string, focused: boolean, visibilityState: string) {
  return { name, focused, visibilityState };
}

test("tapping a notification opens that chat's URL", () => {
  assert.equal(chatPath(clickedChat({ conversationId: CHAT })), `/?c=${CHAT}`);
});

test("a tap without a readable chat opens the chat list, never a crafted path", () => {
  assert.equal(chatPath(clickedChat({ conversationId: "//evil.test" })), "/");
  assert.equal(chatPath(clickedChat(null)), "/");
  assert.equal(chatPath(clickedChat({})), "/");
  assert.equal(chatPath(clickedChat({ conversationId: FALLBACK_NOTICE.conversationId })), "/");
});

test("an open window is reused: focused first, then visible, then any", () => {
  const hidden = window("hidden", false, "hidden");
  const visible = window("visible", false, "visible");
  const focused = window("focused", true, "visible");

  assert.equal(pickWindow([hidden, visible, focused])?.name, "focused");
  assert.equal(pickWindow([hidden, visible])?.name, "visible");
  assert.equal(pickWindow([hidden])?.name, "hidden");
  assert.equal(pickWindow([]), null);
});

test("the worker shows the server's notice and nothing it can't read", () => {
  const notice = { conversation_id: CHAT, title: "Fix queue", body: "Finished", tag: "t" };

  assert.deepEqual(readPushNotice(notice), {
    conversationId: CHAT,
    title: "Fix queue",
    body: "Finished",
    tag: "t",
  });
  assert.equal(readPushNotice({ ...notice, conversation_id: "x" }), null);
  assert.equal(readPushNotice({ ...notice, title: "" }), null);
  assert.equal(readPushNotice({ ...notice, body: "x".repeat(500) }), null);
  assert.equal(readPushNotice("Finished"), null);
});

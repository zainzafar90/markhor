import assert from "node:assert/strict";
import { test } from "node:test";

import { OPEN_CHAT_MESSAGE as WORKER_MESSAGE } from "./push-click-route.ts";
import { BEAT_MS, OPEN_CHAT_MESSAGE, beatDue, openChatRequest } from "./push-presence.ts";

const CHAT = "01920000-0000-7000-8000-00000000c001";

test("the page tells the server on a chat change or once a beat, not on every event", () => {
  assert.equal(beatDue(null, CHAT, 0), true);
  assert.equal(beatDue({ chat: CHAT, at: 0 }, CHAT, BEAT_MS - 1), false);
  assert.equal(beatDue({ chat: CHAT, at: 0 }, CHAT, BEAT_MS), true);
  assert.equal(beatDue({ chat: CHAT, at: 0 }, null, 1), true);
});

test("the page opens the chat a tapped notification names, and nothing else", () => {
  assert.equal(OPEN_CHAT_MESSAGE, WORKER_MESSAGE);
  assert.equal(openChatRequest({ type: OPEN_CHAT_MESSAGE, conversationId: CHAT }), CHAT);
  assert.equal(openChatRequest({ type: "markhor.open-chat", conversationId: CHAT }), CHAT);
  assert.equal(openChatRequest({ type: "other", conversationId: CHAT }), null);
  assert.equal(openChatRequest({ type: OPEN_CHAT_MESSAGE, conversationId: "../x" }), null);
  assert.equal(openChatRequest(null), null);
});

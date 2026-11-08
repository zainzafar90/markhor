import assert from "node:assert/strict";
import { test } from "node:test";

import { OPEN_CHAT_MESSAGE as WORKER_MESSAGE } from "./push-click-route.ts";
import {
  BEAT_MS,
  OPEN_CHAT_MESSAGE,
  beatDue,
  openChatRequest,
  presenceBody,
} from "./push-presence.ts";

const CHAT = "01920000-0000-7000-8000-00000000c001";

test("the page tells the server on a chat change or once a beat, not on every event", () => {
  assert.equal(beatDue(null, CHAT, 0), true);
  assert.equal(beatDue({ chat: CHAT, at: 0 }, CHAT, BEAT_MS - 1), false);
  assert.equal(beatDue({ chat: CHAT, at: 0 }, CHAT, BEAT_MS), true);
  assert.equal(beatDue({ chat: CHAT, at: 0 }, null, 1), true);
});

test("a hidden page sends one away report, then stays quiet", () => {
  assert.equal(beatDue(null, null, 0), false);
  assert.equal(beatDue({ chat: null, at: 0 }, null, BEAT_MS * 3), false);
});

test("every report names its window so tabs do not overwrite each other", () => {
  assert.deepEqual(presenceBody("sub", CHAT, "win"), {
    subscription_id: "sub",
    conversation_id: CHAT,
    window_id: "win",
  });
});

test("the page opens the chat a tapped notification names, and nothing else", () => {
  assert.equal(OPEN_CHAT_MESSAGE, WORKER_MESSAGE);
  assert.equal(openChatRequest({ type: OPEN_CHAT_MESSAGE, conversationId: CHAT }), CHAT);
  assert.equal(openChatRequest({ type: "other", conversationId: CHAT }), null);
  assert.equal(openChatRequest({ type: OPEN_CHAT_MESSAGE, conversationId: "../x" }), null);
  assert.equal(openChatRequest(null), null);
});

import assert from "node:assert/strict";
import { test } from "node:test";

import { islandChatSession } from "./usage-island-session.ts";

const home = { environment: { key: "home" } };
const paired = { environment: { key: "paired" } };
const sessions = [home, paired];
const chats = [[{ conversation_id: "local-chat" }], [{ conversation_id: "remote-chat" }]];

test("usage island resolves the paired chat's session before querying context", () => {
  assert.equal(islandChatSession(sessions, chats, "remote-chat"), paired);
  assert.equal(islandChatSession(sessions, chats, "local-chat"), home);
});

test("usage island never substitutes the host for an unknown or unselected chat", () => {
  assert.equal(islandChatSession(sessions, chats, "missing"), null);
  assert.equal(islandChatSession(sessions, chats, null), null);
  assert.equal(islandChatSession(sessions, [undefined, undefined], "remote-chat"), null);
});

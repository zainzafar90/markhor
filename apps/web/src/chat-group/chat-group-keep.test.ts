import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../api/uuid-v7.ts";
import { groupBody, groupSetup, THREE, value } from "../mock/mock-chat-group-fixture.ts";
import { keepChat, keepConfirmText } from "./chat-group-keep.ts";

test("the confirm says the others are archived and their worktrees stay for cleanup", () => {
  const text = keepConfirmText("Codex", 2);

  assert.match(text, /2 other chats are archived/);
  assert.match(text, /worktrees stay/);
});

test("one other chat reads in the singular", () => {
  assert.match(keepConfirmText("Codex", 1), /1 other chat is archived/);
});

test("keeping through the mock archives the others and reports the kept chat", async () => {
  const setup = await groupSetup();
  const made = value(await setup.api.createChatGroup(groupBody(setup, THREE)));
  const keep = made.group.members[2]?.conversation_id ?? "";
  const outcome = await keepChat(setup.api, made.group.group_id, keep, "Mac");

  assert.ok(outcome.kind === "kept");
  assert.equal(outcome.reply.kept, keep);
  assert.equal(outcome.reply.archived.length, 2);
  assert.equal(value(await setup.api.listArchivedConversations()).conversations.length, 2);
});

test("keeping in a group the server lacks fails with the server's copy, not a silent success", async () => {
  const setup = await groupSetup();
  const outcome = await keepChat(setup.api, uuidV7(), setup.openChat, "Mac");

  assert.ok(outcome.kind === "failed");
  assert.match(outcome.message, /Not found on Mac/);
});

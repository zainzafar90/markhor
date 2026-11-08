import assert from "node:assert/strict";
import { test } from "node:test";

import { buildGroupRequest, newChatGroupIds } from "../chat-group/chat-group-request.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import { errorOf, groupBody, groupSetup, later, THREE, value } from "./mock-chat-group-fixture.ts";

test("three targets make three chats in three worktrees with one first prompt", async () => {
  const setup = await groupSetup();
  const made = value(await setup.api.createChatGroup(groupBody(setup, THREE)));
  const chats = value(await setup.api.listConversations()).conversations;

  assert.equal(made.group.members.length, 3);
  assert.ok(made.group.members.every((member) => member.state === "started"));
  assert.equal(chats.length, 3);
  assert.equal(new Set(chats.map((chat) => chat.worktree_id)).size, 3);
  assert.deepEqual(
    made.group.members.map((member) => member.label),
    ["Claude Code opus", "Codex", "Claude Code sonnet"],
  );
  assert.ok(chats.every((chat) => chat.title.startsWith("Fix the flaky login test. · ")));
});

test("every chat gets a reply from the mock agent, so the compare view has text", async () => {
  const setup = await groupSetup();

  value(await setup.api.createChatGroup(groupBody(setup, THREE)));
  await later(300);

  for (const chat of value(await setup.api.listConversations()).conversations) {
    const page = value(await setup.api.getBlocks(chat.conversation_id, null));

    assert.ok(
      page.blocks.some((block) => block.kind === "assistant_text"),
      chat.title,
    );
  }
});

test("posting the same request again replays and makes three chats, not six", async () => {
  const setup = await groupSetup();
  const body = groupBody(setup, THREE);
  const first = await setup.api.createChatGroup(body);
  const again = await setup.api.createChatGroup(body);

  assert.equal(first.kind === "ok" && first.status, 201);
  assert.equal(again.kind === "ok" && again.status, 200);
  assert.equal(value(again).replayed, true);
  assert.equal(value(await setup.api.listConversations()).conversations.length, 3);
});

test("the same group id with another request is refused as a conflict", async () => {
  const setup = await groupSetup();
  const body = groupBody(setup, THREE);

  value(await setup.api.createChatGroup(body));

  assert.equal(
    errorOf(await setup.api.createChatGroup({ ...body, text: "Something else." })),
    "group_id_conflict",
  );
});

test("a harness the server does not run fails alone, so the other targets still start", async () => {
  const setup = await groupSetup(["claude"]);
  const made = value(await setup.api.createChatGroup(groupBody(setup, THREE)));
  const states = made.group.members.map((member) => member.state);

  assert.deepEqual(states, ["started", "failed", "started"]);
  assert.match(made.group.members[1]?.failure ?? "", /codex is not enabled/);
});

test("a retry of a partly failed group starts nothing twice and fails the same target again", async () => {
  const setup = await groupSetup(["claude"]);
  const body = groupBody(setup, THREE);

  value(await setup.api.createChatGroup(body));

  const retry = value(await setup.api.createChatGroup(body));

  assert.equal(retry.replayed, true);
  assert.deepEqual(
    retry.group.members.map((member) => member.state),
    ["started", "failed", "started"],
  );
  assert.equal(value(await setup.api.listConversations()).conversations.length, 2);
});

test("a shared folder refuses a target that is not in ask mode", async () => {
  const setup = await groupSetup();
  const body = groupBody(setup, THREE, { placement: "in_folder" });

  assert.equal(errorOf(await setup.api.createChatGroup(body)), "invalid");
});

test("a chat that already has messages cannot be the open chat of a group", async () => {
  const setup = await groupSetup();

  value(await setup.api.createChatGroup(groupBody(setup, THREE)));

  const second = groupBody(setup, THREE);

  assert.equal(errorOf(await setup.api.createChatGroup(second)), "invalid");
});

test("one more target than four is refused instead of cut", async () => {
  const setup = await groupSetup();
  const five = [...THREE, ...THREE.slice(0, 2)];

  assert.equal(errorOf(await setup.api.createChatGroup(groupBody(setup, five))), "invalid");
});

test("a file staged on the open chat is linked to every chat, so it is uploaded once", async () => {
  const setup = await groupSetup();
  const upload = uuidV7();

  value(
    await setup.api.createAttachment(setup.openChat, {
      attachment_id: upload,
      name: "notes.txt",
      mime: "text/plain",
      kind: "file",
      size: 3,
    }),
  );
  value(await setup.api.putAttachmentChunk(upload, 0, new Blob(["abc"])));

  const body = groupBody(setup, THREE, { attachments: [upload] });
  const made = value(await setup.api.createChatGroup(body));
  const uploads = [...setup.api.server.journal.uploads.values()];

  assert.ok(made.group.members.every((member) => member.state === "started"));
  assert.equal(uploads.length, 3);
  assert.ok(uploads.every((each) => each.state === "claimed" && each.ref.size === 3));
  assert.equal(new Set(uploads.map((each) => each.conversationId)).size, 3);
});

test("with the open chat out every target is a new started chat and the open chat stays empty", async () => {
  const setup = await groupSetup();
  const request = buildGroupRequest(newChatGroupIds(null, 3), {
    text: "Fix the flaky login test.",
    projectId: setup.projectId,
    placement: "worktree",
    targets: THREE,
    attachments: [],
    imagesAsFiles: false,
  });
  const made = value(await setup.api.createChatGroup(request));
  const chats = value(await setup.api.listConversations()).conversations;

  assert.ok(made.group.members.every((member) => member.state === "started"));
  assert.equal(chats.length, 4);
  assert.equal(
    made.group.members.some((member) => member.conversation_id === setup.openChat),
    false,
  );
});

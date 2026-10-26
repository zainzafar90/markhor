import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../api/uuid-v7.ts";
import { errorOf, groupBody, groupSetup, THREE, value } from "./mock-chat-group-fixture.ts";

test("an open group is listed with its members, and gone once one is kept", async () => {
  const setup = await groupSetup();

  value(await setup.api.createChatGroup(groupBody(setup, THREE)));

  const open = value(await setup.api.listChatGroups()).groups;

  assert.equal(open.length, 1);
  assert.equal(open[0]?.members.length, 3);

  const [group] = open;

  assert.ok(group);
  value(await setup.api.keepGroupChat(group.group_id, { conversation_id: setup.openChat }));
  assert.equal(value(await setup.api.listChatGroups()).groups.length, 0);
});

test("keeping a chat archives the others and leaves their worktrees for cleanup", async () => {
  const setup = await groupSetup();
  const made = value(await setup.api.createChatGroup(groupBody(setup, THREE)));
  const keep = made.group.members[1]?.conversation_id ?? "";
  const kept = value(await setup.api.keepGroupChat(made.group.group_id, { conversation_id: keep }));
  const live = value(await setup.api.listConversations()).conversations;
  const worktrees = value(await setup.api.listWorktrees(null)).worktrees;

  assert.equal(kept.kept, keep);
  assert.equal(kept.archived.length, 2);
  assert.deepEqual(
    live.map((chat) => chat.conversation_id),
    [keep],
  );
  assert.equal(worktrees.length, 3);
  assert.ok(worktrees.every((worktree) => worktree.state !== "removed"));
});

test("keeping the same chat twice replays, but keeping another is refused", async () => {
  const setup = await groupSetup();
  const made = value(await setup.api.createChatGroup(groupBody(setup, THREE)));
  const [first, second] = made.group.members;

  assert.ok(first && second);
  value(
    await setup.api.keepGroupChat(made.group.group_id, { conversation_id: first.conversation_id }),
  );

  const again = value(
    await setup.api.keepGroupChat(made.group.group_id, { conversation_id: first.conversation_id }),
  );

  assert.equal(again.replayed, true);
  assert.equal(
    errorOf(
      await setup.api.keepGroupChat(made.group.group_id, {
        conversation_id: second.conversation_id,
      }),
    ),
    "invalid",
  );
});

test("keeping in an unknown group says not found", async () => {
  const setup = await groupSetup();

  assert.equal(
    errorOf(await setup.api.keepGroupChat(uuidV7(), { conversation_id: setup.openChat })),
    "not_found",
  );
});

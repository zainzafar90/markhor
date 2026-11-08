import assert from "node:assert/strict";
import { test } from "node:test";

import type {
  ChatGroupView,
  GroupMemberView,
} from "../contract/conversation/chat-group-contract.ts";
import { memoryStorage } from "../send/send-record.ts";
import { buildGroupRequest, newChatGroupIds } from "./chat-group-request.ts";
import {
  clearPending,
  clearPendingFor,
  readPending,
  savePending,
  savePendingFor,
} from "./chat-group-pending.ts";
import { failedMembers, startedText } from "./chat-group-progress.ts";

function member(position: number, state: GroupMemberView["state"]): GroupMemberView {
  return {
    position,
    conversation_id: `01920000-0000-7000-8000-00000000c00${position}`,
    command_id: `01920000-0000-7000-8000-00000000a00${position}`,
    label: `Claude Code #${position + 1}`,
    harness: "claude",
    model: null,
    effort: null,
    state,
    failure: state === "failed" ? "not enabled" : null,
    worktree_id: null,
  };
}

function group(states: GroupMemberView["state"][]): ChatGroupView {
  return {
    group_id: "01920000-0000-7000-8000-00000000f001",
    title: "Fix it",
    placement: "worktree",
    project_id: null,
    created_at: "2026-10-26T10:00:00Z",
    members: states.map((state, index) => member(index, state)),
  };
}

test("three started out of four reads 3 of 4 started", () => {
  assert.equal(startedText(group(["started", "started", "failed", "started"])), "3 of 4 started");
});

test("failed members are listed so each gets its message", () => {
  const failed = failedMembers(group(["started", "failed", "failed"]));

  assert.deepEqual(
    failed.map((each) => each.position),
    [1, 2],
  );
});

test("a request saved for an unconfirmed send is read back whole, so a reload can retry it", () => {
  const storage = memoryStorage();
  const chat = "01920000-0000-7000-8000-00000000c001";
  const request = buildGroupRequest(newChatGroupIds(chat, 2), {
    text: "Compare.",
    projectId: null,
    placement: "in_folder",
    targets: [
      { harness: "claude", model: null, effort: null },
      { harness: "codex", model: "gpt-5.5", effort: "high" },
    ],
    attachments: [],
    imagesAsFiles: false,
  });

  savePending(storage, chat, request);

  assert.deepEqual(readPending(storage, chat), { kind: "found", request });
});

test("nothing saved reads as none, not as a broken record", () => {
  assert.deepEqual(readPending(memoryStorage(), "01920000-0000-7000-8000-00000000c001"), {
    kind: "none",
  });
});

test("a damaged saved request is reported broken instead of sent", () => {
  const storage = memoryStorage();
  const chat = "01920000-0000-7000-8000-00000000c001";

  storage.setItem(`markhor.chat-group.v1:${chat}`, '{"group_id":"nope"}');

  assert.equal(readPending(storage, chat).kind, "broken");
});

test("a cleared request is gone once every member has started", () => {
  const storage = memoryStorage();
  const chat = "01920000-0000-7000-8000-00000000c001";
  const request = buildGroupRequest(newChatGroupIds(chat, 2), {
    text: "Compare.",
    projectId: null,
    placement: "in_folder",
    targets: [
      { harness: "claude", model: null, effort: null },
      { harness: "claude", model: null, effort: null },
    ],
    attachments: [],
    imagesAsFiles: false,
  });

  savePending(storage, chat, request);
  clearPending(storage, chat);

  assert.deepEqual(readPending(storage, chat), { kind: "none" });
});

test("a pending group is found by its group id as well as by the open chat", () => {
  const storage = memoryStorage();
  const chat = "01920000-0000-7000-8000-00000000c001";
  const request = buildGroupRequest(newChatGroupIds(chat, 2), {
    text: "Fix it",
    projectId: null,
    placement: "in_folder",
    targets: [
      { harness: "claude", model: null, effort: null },
      { harness: "codex", model: null, effort: null },
    ],
    attachments: [],
    imagesAsFiles: false,
  });

  savePendingFor(storage, chat, request);

  assert.deepEqual(readPending(storage, request.group_id), { kind: "found", request });

  clearPendingFor(storage, chat, request);

  assert.equal(readPending(storage, request.group_id).kind, "none");
  assert.equal(readPending(storage, chat).kind, "none");
});

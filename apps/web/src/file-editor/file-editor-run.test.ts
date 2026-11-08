import assert from "node:assert/strict";
import { test } from "node:test";

import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { agentWorksHere } from "./file-editor-run.ts";

type Chat = Pick<ConversationSummary, "conversation_id" | "status" | "project_id" | "worktree_id">;

function chat(
  id: string,
  status: Chat["status"],
  project: string | null,
  tree: string | null,
): Chat {
  return { conversation_id: id, status, project_id: project, worktree_id: tree };
}

test("this chat running counts", () => {
  assert.equal(agentWorksHere([chat("a", "running", "p", null)], "a"), true);
});

test("another chat running in the same folder counts", () => {
  const chats = [chat("a", "idle", "p", null), chat("b", "running", "p", null)];

  assert.equal(agentWorksHere(chats, "a"), true);
});

test("another project or worktree does not count", () => {
  const chats = [
    chat("a", "idle", "p", null),
    chat("b", "running", "q", null),
    chat("c", "running", "p", "w"),
  ];

  assert.equal(agentWorksHere(chats, "a"), false);
});

test("an idle sibling or an unknown chat does not count", () => {
  assert.equal(agentWorksHere([chat("b", "idle", "p", null)], "a"), false);
  assert.equal(agentWorksHere(undefined, "a"), false);
});

test("chats without a project share nothing", () => {
  const chats = [chat("a", "idle", null, null), chat("b", "running", null, null)];

  assert.equal(agentWorksHere(chats, "a"), false);
});

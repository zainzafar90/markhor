import assert from "node:assert/strict";
import { test } from "node:test";

import type { CreateConversation } from "../contract/conversation/conversation-contract.ts";
import { readCreateConversation } from "../contract/conversation/conversation-contract.ts";
import { createConversation } from "./conversation-create.ts";

function recordingApi(sent: CreateConversation[]): Parameters<typeof createConversation>[0] {
  return {
    createConversation: (body) => {
      sent.push(body);

      return Promise.resolve({
        kind: "rejected",
        status: 400,
        error: { environment_id: null, error: "invalid", message: "recorded" },
        retryAfterMs: null,
      });
    },
  };
}

const sleep = (): Promise<void> => Promise.resolve();

test("an ACP chat sends its agent id", async () => {
  const sent: CreateConversation[] = [];

  await createConversation(
    recordingApi(sent),
    "chat-1",
    "acp",
    { projectId: null, mode: null, acpAgent: "hermes" },
    sleep,
  );

  assert.equal(sent[0]?.harness, "acp");
  assert.equal(sent[0]?.acp_agent, "hermes");
});

test("a native chat sends no agent id at all", async () => {
  const sent: CreateConversation[] = [];

  await createConversation(
    recordingApi(sent),
    "chat-2",
    "claude",
    { projectId: null, mode: null },
    sleep,
  );

  assert.equal(sent[0]?.harness, "claude");
  assert.equal(Object.hasOwn(sent[0] ?? {}, "acp_agent"), false);
});

test("a typed branch is sent atomically with worktree creation", async () => {
  const sent: CreateConversation[] = [];
  const placement = { projectId: "project", mode: "worktree" as const, branch: "fix/login" };

  await createConversation(recordingApi(sent), "chat-3", "claude", placement, sleep);

  assert.equal(Reflect.get(sent[0] ?? {}, "branch"), "fix/login");
});

test("the create reader preserves an optional typed branch", () => {
  const request = {
    conversation_id: "01920000-0000-7000-8000-00000000c001",
    title: null,
    cwd: null,
    branch: "fix/login",
  };

  assert.equal(Reflect.get(readCreateConversation(request), "branch"), "fix/login");
});

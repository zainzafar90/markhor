import assert from "node:assert/strict";
import { test } from "node:test";

import type { CreateConversation } from "../contract/conversation-contract.ts";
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

import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../api/uuid-v7.ts";
import { createConversation } from "../conversations/conversation-create.ts";
import type { Harness } from "../contract/harness-contract.ts";
import { steerCommand } from "../steer/steer-submit.ts";
import { createMockApi } from "./mock-api.ts";

async function waitFor(check: () => boolean, label: string): Promise<void> {
  const deadline = Date.now() + 4_000;

  while (!check()) {
    assert.ok(Date.now() < deadline, `timed out waiting for ${label}`);
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
}

async function runningChat(harness: Harness) {
  const api = createMockApi({ stepDelayMs: 20, harnesses: ["claude", "opencode"] });
  const conversationId = uuidV7();
  const environmentId = api.server.journal.environmentId;

  assert.equal((await createConversation(api, conversationId, harness)).kind, "created");
  await api.submitCommand(conversationId, {
    command_id: uuidV7(),
    kind: "queue_next",
    text: "write a long plan /long",
    settings: { model: null },
    expected_run_id: null,
    expected_environment_id: environmentId,
  });

  const conversation = api.server.journal.conversations.get(conversationId);

  await waitFor(
    () => conversation?.blocks.some((block) => block.kind === "assistant_text") ?? false,
    "run",
  );

  const runId = conversation?.activeRun?.runId ?? "";
  const steer = (text: string, run = runId) =>
    api.submitCommand(
      conversationId,
      steerCommand({ commandId: uuidV7(), text, model: null, runId: run, environmentId }),
    );

  return { api, conversation, steer, runId };
}

test("the mock takes a steer into the live run and marks it delivered", async () => {
  const { conversation, steer } = await runningChat("claude");
  const reply = await steer("use staging");

  assert.ok(reply.kind === "ok" && reply.value.status === "steering");
  await waitFor(
    () =>
      conversation?.blocks.some(
        (block) => block.kind === "user_text" && block.status === "delivered",
      ) ?? false,
    "delivered",
  );

  const order = conversation?.blocks.map((block) => block.kind) ?? [];
  const steerAt =
    conversation?.blocks.findIndex(
      (block) => block.kind === "user_text" && block.status === "delivered",
    ) ?? -1;

  await waitFor(() => (conversation?.blocks.length ?? 0) > steerAt + 1, "text under the steer");
  assert.ok(order.includes("assistant_text"));
  conversation?.activeRun?.stop();
});

test("a steer for another run is a mismatch and nothing is stored", async () => {
  const { conversation, steer } = await runningChat("claude");
  const before = conversation?.blocks.length;
  const reply = await steer("too late", uuidV7());

  assert.ok(reply.kind === "rejected" && reply.error.error === "run_mismatch");
  assert.equal(conversation?.blocks.length, before);
  conversation?.activeRun?.stop();
});

test("the mock OpenCode chat cannot steer and says so", async () => {
  const { api, conversation, steer } = await runningChat("opencode");
  const reply = await steer("nudge");

  assert.ok(reply.kind === "rejected" && reply.error.error === "unsupported");
  assert.deepEqual(api.server.environment().steer_harnesses, ["claude"]);
  conversation?.activeRun?.stop();
});

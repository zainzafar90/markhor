import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../api/uuid-v7.ts";
import { readConversationCreatedReply } from "../contract/conversation/conversation-created-contract.ts";
import { readEnvironmentInfo } from "../contract/workspace/environment-info-contract.ts";
import { createConversation, PROJECTLESS } from "../conversations/conversation-create.ts";
import { createMockApi } from "./mock-api.ts";

const noSleep = async (): Promise<void> => {};

test("create picks the server default when no harness is sent", async () => {
  const api = createMockApi({ stepDelayMs: 1, harnesses: ["codex", "claude"] });
  const outcome = await createConversation(api, uuidV7(), null, PROJECTLESS, noSleep);

  assert.ok(outcome.kind === "created");
  assert.equal(outcome.reply.harness, "codex");
  assert.equal(readConversationCreatedReply(outcome.reply).harness, "codex");
});

test("create with an enabled harness stores it in summary, event and receipt", async () => {
  const api = createMockApi({ stepDelayMs: 1, harnesses: ["claude", "opencode"] });
  const conversationId = uuidV7();
  const outcome = await createConversation(api, conversationId, "opencode", PROJECTLESS, noSleep);

  assert.ok(outcome.kind === "created");
  assert.equal(outcome.reply.harness, "opencode");
  assert.equal(api.server.listConversations().conversations[0]?.harness, "opencode");

  const created = api.server.journal.events.find((event) => event.type === "conversation.created");
  assert.ok(created?.type === "conversation.created");
  assert.equal(created.data.harness, "opencode");
});

test("create with a harness the server did not enable is 422 and stores nothing", async () => {
  const api = createMockApi({ stepDelayMs: 1, harnesses: ["claude"] });
  const conversationId = uuidV7();
  const result = await api.createConversation({
    conversation_id: conversationId,
    title: null,
    cwd: null,
    harness: "codex",
    project_id: null,
    mode: null,
  });

  assert.ok(result.kind === "rejected");
  assert.equal(result.status, 422);
  assert.equal(result.error.error, "unsupported");
  assert.equal(api.server.journal.conversations.size, 0);
  assert.equal(api.server.journal.events.length, 0);

  const outcome = await createConversation(api, conversationId, "codex", PROJECTLESS, noSleep);
  assert.equal(outcome.kind, "failed");
});

test("same id with a different harness conflicts", async () => {
  const api = createMockApi({ stepDelayMs: 1, harnesses: ["claude", "codex"] });
  const conversationId = uuidV7();

  await createConversation(api, conversationId, "claude", PROJECTLESS, noSleep);

  const again = await api.createConversation({
    conversation_id: conversationId,
    title: null,
    cwd: null,
    harness: "codex",
    project_id: null,
    mode: null,
  });

  assert.ok(again.kind === "rejected");
  assert.equal(again.error.error, "conversation_id_conflict");
});

test("environment lists the enabled harnesses, default first", async () => {
  const api = createMockApi({ stepDelayMs: 1, harnesses: ["codex", "claude"] });
  const result = await api.getEnvironment();

  assert.ok(result.kind === "ok");
  assert.deepEqual(readEnvironmentInfo(result.value).harnesses, ["codex", "claude"]);
});

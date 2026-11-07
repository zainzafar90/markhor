import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../api/uuid-v7.ts";
import { createAppSession } from "../app/app-session.ts";
import { createConversation } from "../conversations/conversation-create.ts";
import { retryFailedId } from "../retry-edit/resend-retry-id.ts";
import { NO_EXTRAS } from "../send/send-entry.ts";
import { memoryStorage } from "../send/send-test-kit.ts";
import { createMockApi } from "./mock-api.ts";

const ORIGINAL = "01890a5d-ac96-774b-bcce-b302099a8057";

const clock = {
  now: () => Date.now(),
  setTimeout: (run: () => void, ms: number) => setTimeout(run, ms),
  clearTimeout: (handle: unknown) => clearTimeout(Number(handle)),
};

async function paused(reason: string, by: string | null) {
  const api = createMockApi({ stepDelayMs: 1 });
  const app = createAppSession({
    environment: { key: "test", label: "Test", current: true },
    api,
    storage: memoryStorage(),
    clock,
    onConversationsChanged: () => {},
    onUnauthorized: () => assert.fail("unexpected 401"),
  });
  const chat = uuidV7();

  await app.sync.connect();
  assert.equal((await createConversation(api, chat, null)).kind, "created");

  const conversation = api.server.journal.conversations.get(chat);

  assert.ok(conversation);
  conversation.pausedReason = reason;
  conversation.pausedBy = by;

  const environment = app.sync.snapshot().environment?.environment_id ?? "";

  return { api, app, chat, conversation, environment };
}

/* waits for the mock to accept sends */
async function accepted(api: ReturnType<typeof createMockApi>, count: number): Promise<void> {
  for (let tries = 0; tries < 500 && api.server.journal.commands.size < count; tries += 1) {
    await new Promise((resolve) => setTimeout(resolve, 10));
  }

  assert.equal(api.server.journal.commands.size, count);
}

test("a retry that names the failed run resumes the pause that run wrote", async () => {
  const { api, app, chat, conversation, environment } = await paused("run failed", ORIGINAL);
  const extras = { ...NO_EXTRAS, retry_of: ORIGINAL };

  app.outbox.send(chat, "again", environment, null, extras, retryFailedId(ORIGINAL));
  await accepted(api, 1);

  assert.equal(conversation.pausedReason, null);
});

test("a retry on a chat paused on purpose leaves it paused", async () => {
  const { api, app, chat, conversation, environment } = await paused("dispatch unknown", null);
  const extras = { ...NO_EXTRAS, retry_of: ORIGINAL };

  app.outbox.send(chat, "again", environment, null, extras, retryFailedId(ORIGINAL));
  await accepted(api, 1);

  assert.equal(conversation.pausedReason, "dispatch unknown");
});

test("a retry cannot clear the pause another failure wrote", async () => {
  const { api, app, chat, conversation, environment } = await paused("run failed", uuidV7());
  const extras = { ...NO_EXTRAS, retry_of: ORIGINAL };

  app.outbox.send(chat, "again", environment, null, extras, retryFailedId(ORIGINAL));
  await accepted(api, 1);

  assert.equal(conversation.pausedReason, "run failed");
});

test("a send that retries nothing never touches a pause", async () => {
  const { api, app, chat, conversation, environment } = await paused("run failed", ORIGINAL);

  app.outbox.send(chat, "plain", environment);
  await accepted(api, 1);

  assert.equal(conversation.pausedReason, "run failed");
});

test("a replay of an accepted retry resumes the pause its first accept left", async () => {
  const { api, app, chat, conversation, environment } = await paused("run failed", ORIGINAL);
  const id = retryFailedId(ORIGINAL);

  app.outbox.send(chat, "again", environment, null, NO_EXTRAS, id);
  await accepted(api, 1);
  assert.equal(conversation.pausedReason, "run failed");

  const body = {
    command_id: id,
    kind: "queue_next" as const,
    text: "again",
    settings: { model: null },
    expected_run_id: null,
    expected_environment_id: environment,
    attachments: [],
    images_as_files: false,
    retry_of: ORIGINAL,
  };
  const replay = await api.submitCommand(chat, body);

  assert.equal(replay.kind === "ok" && replay.value.replayed, true);
  assert.equal(conversation.pausedReason, null);
});

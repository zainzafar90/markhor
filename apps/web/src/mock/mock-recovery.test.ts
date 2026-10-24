import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../api/uuid-v7.ts";
import { createAppSession, type AppSession } from "../app/app-session.ts";
import { isRecoveredText } from "../contract/block-contract.ts";
import type { Reconciled, ReconcileOutcome } from "../contract/reconcile-contract.ts";
import { createConversation } from "../conversations/conversation-create.ts";
import { memoryStorage } from "../send/send-test-kit.ts";
import { sendRecoveredAgain } from "../transcript/recovery-send-again.ts";
import { createTranscriptStore, type TranscriptStore } from "../transcript/transcript-store.ts";
import { createMockApi, type MockApi } from "./mock-api.ts";
import { RECOVERED_PAUSE_REASON, RECOVERED_TEXT } from "./mock-recovery.ts";

const fastClock = {
  now: () => Date.now(),
  setTimeout: (run: () => void, ms: number) => setTimeout(run, ms / 100),
  clearTimeout: (handle: unknown) => clearTimeout(handle as ReturnType<typeof setTimeout>),
};

async function waitFor(check: () => boolean, label: string): Promise<void> {
  const deadline = Date.now() + 3_000;

  while (!check()) {
    if (Date.now() > deadline) {
      assert.fail(`timed out waiting for ${label}`);
    }

    await new Promise((resolve) => setTimeout(resolve, 2));
  }
}

type Crash = {
  api: MockApi;
  app: AppSession;
  store: TranscriptStore;
  conversationId: string;
  commandId: string;
  text: string;
};

async function crash(trigger: string): Promise<Crash> {
  const api = createMockApi({ stepDelayMs: 1 });
  const app = createAppSession({
    environment: { key: "test", label: "Test", current: true },
    api,
    storage: memoryStorage(),
    clock: fastClock,
    onConversationsChanged: () => {},
    onUnauthorized: () => assert.fail("unexpected 401"),
  });
  const conversationId = uuidV7();
  const text = `fix the drain ${trigger}`;

  await app.sync.connect();
  assert.equal((await createConversation(api, conversationId, null)).kind, "created");

  const store = app.sync.view(conversationId);
  await waitFor(() => store.phase().kind === "ready", "transcript ready");

  const environmentId = app.sync.snapshot().environment?.environment_id ?? "";
  const commandId = app.outbox.send(conversationId, text, environmentId).command.command_id;

  await waitFor(() => recoveryOf(store, commandId) !== null, "reconciled");
  await waitFor(() => api.server.listConversations().conversations[0]?.status !== "running", "end");
  await new Promise((resolve) => setTimeout(resolve, 10));

  return { api, app, store, conversationId, commandId, text };
}

function typesFor(api: MockApi, commandId: string): string[] {
  return api.server.journal.events
    .filter((event) => event.command_id === commandId)
    .map((event) => event.type);
}

function recoveryOf(store: TranscriptStore, commandId: string): Reconciled | null {
  const block = store.blocks.get(`cmd:${commandId}`);

  return block?.kind === "user_text" ? block.recovery : null;
}

function userStatus(store: TranscriptStore, commandId: string): string | undefined {
  const block = store.blocks.get(`cmd:${commandId}`);

  return block?.kind === "user_text" ? block.status : undefined;
}

const CASES: ReadonlyArray<{
  trigger: string;
  outcome: ReconcileOutcome;
  status: string;
  after: string[];
}> = [
  {
    trigger: "/recover-not-started",
    outcome: "not_started",
    status: "failed",
    after: ["run.ended"],
  },
  {
    trigger: "/recover-completed",
    outcome: "completed",
    status: "completed",
    after: ["run.text", "run.ended"],
  },
  {
    trigger: "/recover-interrupted",
    outcome: "interrupted",
    status: "interrupted",
    after: ["run.ended"],
  },
  { trigger: "/recover-unknown", outcome: "unknown", status: "dispatch_unknown", after: [] },
];

for (const each of CASES) {
  test(`${each.trigger}: dispatch_unknown, reconciled, then its effects`, async () => {
    const { api, app, store, commandId } = await crash(each.trigger);
    const started = each.outcome === "not_started" ? [] : ["run.started", "run.text"];

    assert.deepEqual(typesFor(api, commandId), [
      "command.accepted",
      ...started,
      "run.dispatch_unknown",
      "run.reconciled",
      ...each.after,
    ]);
    assert.equal(recoveryOf(store, commandId)?.outcome, each.outcome);
    assert.equal(userStatus(store, commandId), each.status);
    assert.equal(api.server.journal.commands.get(commandId)?.status, each.status);
    assert.equal(api.server.journal.events.at(-1)?.type, "queue.paused");
    assert.equal(
      api.server.listConversations().conversations[0]?.queue_paused_reason,
      RECOVERED_PAUSE_REASON,
    );
    app.dispose();
  });
}

test("/recover-completed labels only the recovered text", async () => {
  const { store, app } = await crash("/recover-completed");
  const texts = store.blocks
    .order()
    .map((id) => store.blocks.get(id))
    .filter((block) => block?.kind === "assistant_text");

  assert.deepEqual(
    texts.map((block) => block !== undefined && isRecoveredText(block)),
    [false, true],
  );
  assert.ok(texts[1]?.kind === "assistant_text" && texts[1].text === RECOVERED_TEXT);
  app.dispose();
});

test("send again after not_started sends a new command and leaves the old one", async () => {
  const { api, app, store, conversationId, commandId, text } = await crash("/recover-not-started");
  const eventsBefore = typesFor(api, commandId);
  const result = sendRecoveredAgain(app, conversationId, text);

  assert.ok(result.kind === "sent");
  assert.notEqual(result.commandId, commandId);
  await waitFor(() => store.blocks.get(`cmd:${result.commandId}`) !== undefined, "new command");

  const fresh = api.server.journal.commands.get(result.commandId);

  assert.equal(fresh?.text, text);
  assert.equal(fresh?.status, "queued");
  assert.equal(api.server.journal.commands.get(commandId)?.status, "failed");
  assert.equal(userStatus(store, commandId), "failed");
  assert.deepEqual(typesFor(api, commandId), eventsBefore);
  app.dispose();
});

test("a reload reads the recovery note from the page", async () => {
  const { api, app, conversationId, commandId } = await crash("/recover-interrupted");
  const reloaded = createTranscriptStore(conversationId, {
    getBlocks: api.getBlocks,
    onUnauthorized: () => assert.fail("unexpected 401"),
  });

  await reloaded.load();
  assert.deepEqual(recoveryOf(reloaded, commandId), {
    outcome: "interrupted",
    evidence: "the prompt is in Claude's session history without a finished reply",
  });
  app.dispose();
});

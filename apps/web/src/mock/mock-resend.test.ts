import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../api/uuid-v7.ts";
import { createAppSession, type AppSession } from "../app/app-session.ts";
import { sendChatMessage } from "../composer/composer-send.ts";
import { createConversation } from "../conversations/conversation-create.ts";
import { finishResend } from "../retry-edit/resend-finish.ts";
import { resendRewind } from "../retry-edit/resend-rewind.ts";
import { startResend, type ResendDeps } from "../retry-edit/resend-run.ts";
import { createUnsentStore } from "../retry-edit/resend-unsent-store.ts";
import { NO_EXTRAS } from "../send/send-entry.ts";
import { memoryStorage } from "../send/send-test-kit.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { createMockApi, type MockApi } from "./mock-api.ts";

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

type Rig = {
  api: MockApi;
  app: AppSession;
  chat: string;
  store: TranscriptStore;
  prompts: string[];
  deps: ResendDeps;
  unsent: ReturnType<typeof createUnsentStore>;
};

function runsEnded(store: TranscriptStore): number {
  return store.blocks.order().filter((id) => id.startsWith("run:")).length;
}

function settled(rig: Pick<Rig, "api" | "chat" | "store">, runs: number): boolean {
  const conversation = rig.api.server.journal.conversations.get(rig.chat);

  return conversation?.activeRun === null && runsEnded(rig.store) === runs;
}

async function chatWithTurns(count: number, inProject: boolean): Promise<Rig> {
  const api = createMockApi({ stepDelayMs: 1 });
  const app = createAppSession({
    environment: { key: "test", label: "Test", current: true },
    api,
    storage: memoryStorage(),
    clock: fastClock,
    onConversationsChanged: () => {},
    onUnauthorized: () => assert.fail("unexpected 401"),
  });
  const chat = uuidV7();

  await app.sync.connect();
  assert.equal((await createConversation(api, chat, null)).kind, "created");

  const conversation = api.server.journal.conversations.get(chat);

  assert.ok(conversation);
  conversation.projectId = inProject ? uuidV7() : null;

  const store = app.sync.view(chat);
  const environment = app.sync.snapshot().environment;
  const prompts: string[] = [];

  await waitFor(() => store.phase().kind === "ready", "transcript ready");

  for (let turn = 0; turn < count; turn += 1) {
    const sent = app.outbox.send(chat, `prompt ${turn}`, environment?.environment_id ?? "");

    prompts.push(`cmd:${sent.command.command_id}`);
    await waitFor(() => settled({ api, chat, store }, turn + 1), `turn ${turn} done`);
  }

  const unsent = createUnsentStore(memoryStorage());
  const deps: ResendDeps = {
    api,
    rewind: resendRewind({ api, unsent }, chat),
    chat,
    newestUserOrdinal: store.blocks.newestUserOrdinal,
    onUnauthorized: () => assert.fail("unexpected 401"),
    cancelled: () => false,
    finish: (text, id) =>
      finishResend(
        {
          unsent,
          send: (body, commandId) => sendChatMessage(app, store, body, null, NO_EXTRAS, commandId),
        },
        chat,
        id,
        text,
      ),
  };

  return { api, app, chat, store, prompts, deps, unsent };
}

function shownPrompts(store: TranscriptStore): string[] {
  return store.blocks
    .order()
    .map((id) => store.blocks.get(id))
    .flatMap((block) =>
      block?.kind === "user_text" && block.rewound === undefined ? [block.text] : [],
    );
}

function foldedCount(store: TranscriptStore): number {
  return store.blocks
    .order()
    .filter((id) => id.startsWith("cmd:") && store.blocks.get(id)?.rewound !== undefined).length;
}

test("retry on the newest turn folds it and runs the same text as a new turn", async () => {
  const rig = await chatWithTurns(2, true);
  const started = await startResend(rig.deps, rig.prompts[1] ?? "", null);

  assert.deepEqual(started, { kind: "done", outcome: { kind: "sent" } });
  await waitFor(() => settled(rig, 3) && foldedCount(rig.store) === 1, "the retried turn");
  assert.deepEqual(shownPrompts(rig.store), ["prompt 0", "prompt 1"]);
  assert.equal(rig.unsent.list(rig.chat).length, 0);
});

test("edit folds the turn and runs the edited text, not the old one", async () => {
  const rig = await chatWithTurns(1, true);

  await startResend(rig.deps, rig.prompts[0] ?? "", "a better question");
  await waitFor(() => settled(rig, 2) && foldedCount(rig.store) === 1, "the edited turn");

  assert.deepEqual(shownPrompts(rig.store), ["a better question"]);
});

test("an earlier turn waits for the confirm and sends nothing until it is given", async () => {
  const rig = await chatWithTurns(3, true);
  const started = await startResend(rig.deps, rig.prompts[0] ?? "", null);

  assert.equal(started.kind, "confirm");
  assert.equal(started.kind === "confirm" && started.prepared.preview.turns, 3);
  assert.equal(foldedCount(rig.store), 0);
  assert.equal(runsEnded(rig.store), 3);
  assert.deepEqual(shownPrompts(rig.store), ["prompt 0", "prompt 1", "prompt 2"]);
});

test("a chat outside a project skips the confirm on its newest turn", async () => {
  const rig = await chatWithTurns(1, false);
  const started = await startResend(rig.deps, rig.prompts[0] ?? "", null);

  assert.notEqual(started.kind, "confirm");
});

test("a chat outside a project still confirms an earlier turn", async () => {
  const rig = await chatWithTurns(3, false);
  const started = await startResend(rig.deps, rig.prompts[0] ?? "", null);

  assert.equal(started.kind, "confirm");
  assert.equal(started.kind === "confirm" && started.prepared.preview.files.state, "unavailable");
});

test("pi cannot go back, so nothing is rewound or sent", async () => {
  const rig = await chatWithTurns(1, true);
  const conversation = rig.api.server.journal.conversations.get(rig.chat);

  assert.ok(conversation);
  conversation.harness = "pi";

  const started = await startResend(rig.deps, rig.prompts[0] ?? "", null);

  assert.deepEqual(started, { kind: "failed", message: "pi cannot rewind a chat yet" });
  assert.equal(foldedCount(rig.store), 0);
  assert.equal(runsEnded(rig.store), 1);
});

test("a retry from a stale view is refused and nothing is sent twice", async () => {
  const rig = await chatWithTurns(2, true);
  const stale: ResendDeps = { ...rig.deps, newestUserOrdinal: () => 1 };
  const started = await startResend(stale, rig.prompts[1] ?? "", null);

  assert.equal(started.kind === "failed" && started.message.startsWith("This chat changed"), true);
  assert.equal(foldedCount(rig.store), 0);
  assert.equal(runsEnded(rig.store), 2);
});

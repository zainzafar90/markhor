import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../api/uuid-v7.ts";
import { createAppSession, type AppSession } from "../app/app-session.ts";
import { createConversation } from "../conversations/conversation-create.ts";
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

type Rig = { api: MockApi; app: AppSession; chat: string; store: TranscriptStore };

async function chatWithTurns(count: number): Promise<Rig & { prompts: string[] }> {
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

  const store = app.sync.view(chat);
  const environment = app.sync.snapshot().environment;
  const prompts: string[] = [];

  await waitFor(() => store.phase().kind === "ready", "transcript ready");

  for (let turn = 0; turn < count; turn += 1) {
    const sent = app.outbox.send(chat, `prompt ${turn}`, environment?.environment_id ?? "");

    prompts.push(`cmd:${sent.command.command_id}`);
    await waitFor(
      () =>
        store.blocks.get(prompts[turn] ?? "")?.kind === "user_text" && idle({ api, chat, store }),
      `turn ${turn} done`,
    );
  }

  return { api, app, chat, store, prompts };
}

function idle(rig: Pick<Rig, "api" | "chat" | "store">): boolean {
  const conversation = rig.api.server.journal.conversations.get(rig.chat);

  return (
    conversation?.activeRun === null &&
    rig.store.activeRunId() === null &&
    rig.store.blocks.order().some((id) => id.startsWith("run:"))
  );
}

function runsEnded(store: TranscriptStore): number {
  return store.blocks.order().filter((id) => id.startsWith("run:")).length;
}

function folded(store: TranscriptStore): string[] {
  return store.blocks
    .order()
    .filter((id) => store.blocks.get(id)?.rewound !== undefined && id.startsWith("cmd:"));
}

test("rewinding folds the turn live, hands back its text and offers undo", async () => {
  const { api, chat, store, prompts } = await chatWithTurns(3);
  const target = prompts[1] ?? "";
  const done = await api.rewind(chat, {
    command_id: uuidV7(),
    block_id: target,
    expected: store.blocks.newestUserOrdinal(),
  });

  assert.equal(done.kind, "ok", JSON.stringify(done));
  assert.equal(done.kind === "ok" && done.value.text, "prompt 1");
  await waitFor(() => folded(store).length === 2, "the fold");
  assert.deepEqual(folded(store), [prompts[1], prompts[2]]);

  const state = await api.getRewindState(chat);

  assert.equal(state.kind === "ok" && state.value.rewind?.undoable, true);
});

test("a view that is out of date is refused and nothing folds", async () => {
  const { api, chat, store, prompts } = await chatWithTurns(2);
  const refused = await api.rewind(chat, {
    command_id: uuidV7(),
    block_id: prompts[0] ?? "",
    expected: store.blocks.newestUserOrdinal() - 1,
  });

  assert.equal(refused.kind === "rejected" && refused.error.error, "rewind_stale");
  assert.deepEqual(folded(store), []);
});

test("undo shows the turns again and ends the offer", async () => {
  const { api, chat, store, prompts } = await chatWithTurns(2);
  const id = uuidV7();

  await api.rewind(chat, {
    command_id: id,
    block_id: prompts[1] ?? "",
    expected: store.blocks.newestUserOrdinal(),
  });
  await waitFor(() => folded(store).length === 1, "the fold");

  const undone = await api.undoRewind(chat, id);

  assert.equal(undone.kind, "ok");
  await waitFor(() => folded(store).length === 0, "turns shown again");

  const state = await api.getRewindState(chat);

  assert.equal(state.kind === "ok" && state.value.rewind, null);
});

test("a started turn seals the undo", async () => {
  const rig = await chatWithTurns(2);
  const { api, app, chat, store, prompts } = rig;
  const id = uuidV7();
  const environment = app.sync.snapshot().environment;

  await api.rewind(chat, {
    command_id: id,
    block_id: prompts[1] ?? "",
    expected: store.blocks.newestUserOrdinal(),
  });
  app.outbox.send(chat, "after the cut", environment?.environment_id ?? "");
  await waitFor(() => idle(rig) && runsEnded(store) === 3, "the next turn");

  const undone = await api.undoRewind(chat, id);

  assert.equal(undone.kind === "rejected" && undone.error.error, "rewind_stale");
});

test("a fork opens as a new chat with read-only history and a seam back", async () => {
  const { api, chat, prompts } = await chatWithTurns(2);
  const copy = uuidV7();
  const made = await api.forkChat(chat, { conversation_id: copy, block_id: prompts[0] ?? "" });

  assert.equal(made.kind, "ok");

  const page = await api.getBlocks(copy, null);
  const blocks =
    page.kind === "ok" ? page.value.blocks.toSorted((a, b) => a.ordinal - b.ordinal) : [];
  const kinds = blocks.map((block) => block.kind);

  assert.deepEqual(kinds.slice(-1), ["fork_seam"]);
  assert.ok(kinds.includes("user_text"));
  assert.ok(blocks.every((block) => block.command_id === null));
});

test("pi cannot rewind or fork a chat yet, and says why", async () => {
  const { api, chat, prompts } = await chatWithTurns(1);
  const conversation = api.server.journal.conversations.get(chat);

  assert.ok(conversation);
  conversation.harness = "pi";

  const seen = await api.previewRewind(chat, prompts[0] ?? "");
  const forked = await api.forkChat(chat, {
    conversation_id: uuidV7(),
    block_id: prompts[0] ?? "",
  });

  assert.equal(
    seen.kind === "ok" && seen.value.chat.state === "unavailable" && seen.value.chat.reason,
    "pi cannot rewind a chat yet",
  );
  assert.equal(forked.kind === "rejected" && forked.error.error, "unsupported");
});

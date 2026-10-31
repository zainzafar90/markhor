import assert from "node:assert/strict";
import { test } from "node:test";

import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import { createMockApi } from "../../mock/mock-api.ts";
import { fillerTurns, seedConversation } from "../../mock/mock-seed.ts";
import { createTranscriptStore } from "../store/transcript-store.ts";

async function setup(): Promise<{
  api: ReturnType<typeof createMockApi>;
  conversationId: string;
  befores: Array<number | null>;
  store: ReturnType<typeof createTranscriptStore>;
}> {
  const api = createMockApi({ stepDelayMs: 1 });
  const conversationId = seedConversation(api, "Long", fillerTurns(100));
  const befores: Array<number | null> = [];
  const store = createTranscriptStore(conversationId, {
    getBlocks: (id, before) => {
      befores.push(before);
      return api.getBlocks(id, before);
    },
    onUnauthorized: () => assert.fail("unexpected 401"),
  });

  await store.load();

  return { api, conversationId, befores, store };
}

async function hitFor(api: ReturnType<typeof createMockApi>, q: string) {
  const result = await api.search(q);

  assert.ok(result.kind === "ok");

  const hit = result.value.hits[0];

  assert.ok(hit);
  return hit;
}

test("jumping to an old hit loads the page ending 50 blocks after it", async () => {
  const { api, befores, store } = await setup();
  const hit = await hitFor(api, "Question 12:");

  assert.equal(store.blocks.get(hit.block_id), undefined);

  await store.jumpTo({ blockId: hit.block_id, ordinal: hit.ordinal });

  assert.deepEqual(befores, [null, hit.ordinal + 50]);
  assert.ok(store.blocks.get(hit.block_id));
  assert.equal(store.focus(), hit.block_id);

  const phase = store.phase();
  assert.ok(phase.kind === "ready");
  assert.equal(phase.window, "history");
  assert.ok(
    store.blocks.order().every((id) => (store.blocks.get(id)?.ordinal ?? 0) < hit.ordinal + 50),
  );

  store.clearFocus();
  assert.equal(store.focus(), null);
});

test("a hit already on screen is focused without a reload", async () => {
  const { api, befores, store } = await setup();
  const hit = await hitFor(api, "Question 100:");

  await store.jumpTo({ blockId: hit.block_id, ordinal: hit.ordinal });

  assert.deepEqual(befores, [null]);
  assert.equal(store.focus(), hit.block_id);

  const phase = store.phase();
  assert.ok(phase.kind === "ready" && phase.window === "latest");
});

test("live events wait while an older window shows, and load() returns to latest", async () => {
  const { api, conversationId, store } = await setup();
  const hit = await hitFor(api, "Question 12:");

  const text = (seq: number, blockId: string): MarkhorEvent => ({
    environment_id: api.server.journal.environmentId,
    journal_generation: api.server.journal.generation,
    seq,
    conversation_id: conversationId,
    run_id: "01920000-0000-7000-8000-0000000000r1",
    command_id: null,
    at: "2026-10-24T03:00:00Z",
    type: "run.text",
    data: { block_id: blockId, text: "late" },
  });

  await store.jumpTo({ blockId: hit.block_id, ordinal: hit.ordinal });
  store.applyEvent(text(api.server.journal.seq + 1, "txt:late:0"));
  assert.equal(store.blocks.get("txt:late:0"), undefined);

  await store.load();
  store.applyEvent(text(api.server.journal.seq + 1, "txt:live:0"));

  const phase = store.phase();
  assert.ok(phase.kind === "ready" && phase.window === "latest");
  assert.equal(store.focus(), null);
  assert.ok(store.blocks.get("txt:live:0"));
});

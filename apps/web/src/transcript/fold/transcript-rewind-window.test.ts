import assert from "node:assert/strict";
import { test } from "node:test";

import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import { createMockApi } from "../../mock/mock-api.ts";
import { fillerTurns, seedConversation } from "../../mock/mock-seed.ts";
import { createTranscriptStore } from "../store/transcript-store.ts";

test("an older history window folds and unhides when another device rewinds", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const conversationId = seedConversation(api, "History", fillerTurns(100));
  const store = createTranscriptStore(conversationId, {
    getBlocks: api.getBlocks,
    onUnauthorized: () => assert.fail("unexpected 401"),
  });

  await store.load();
  await store.loadAround(20);

  const before = store.blocks.order();
  const event: MarkhorEvent = {
    environment_id: "e",
    journal_generation: 1,
    seq: store.appliedSeq() + 1,
    conversation_id: conversationId,
    run_id: null,
    command_id: null,
    at: "2026-10-26T00:00:00Z",
    type: "conversation.rewound",
    data: {
      rewind_id: "cut",
      drops_run: "r",
      from_ordinal: 1,
      turns: 100,
      restore_id: null,
      files_restored: 0,
      cut: null,
    },
  };

  store.applyEvent(event);
  assert.ok(before.length > 0);
  assert.equal(store.blocks.rewoundIds().size, before.length);
  store.applyEvent({
    ...event,
    seq: event.seq + 1,
    type: "conversation.rewind_undone",
    data: { rewind_id: "cut" },
  });
  assert.equal(store.blocks.rewoundIds().size, 0);
  store.dispose();
});

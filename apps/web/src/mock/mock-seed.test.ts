import assert from "node:assert/strict";
import { test } from "node:test";

import { PAGE_LIMIT } from "../api/markhor-api.ts";
import { createMockApi } from "./mock-api.ts";
import { fillerTurns, seedConversation } from "./mock-seed.ts";

const PAGE_BYTE_LIMIT = 256 * 1024;

test("the 50,000-message mock pages ≤ 100 blocks and ≤ 256 KiB", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const conversationId = seedConversation(api, "50k", fillerTurns(25_000));
  const conversation = api.server.journal.conversations.get(conversationId);
  const messages = conversation?.blocks.filter(
    (block) => block.kind === "user_text" || block.kind === "assistant_text",
  );

  assert.equal(messages?.length, 50_000);

  const started = performance.now();
  const first = await api.getBlocks(conversationId, null);
  const elapsed = performance.now() - started;

  assert.ok(first.kind === "ok");
  assert.ok(first.value.blocks.length <= PAGE_LIMIT);
  assert.ok(JSON.stringify(first.value).length <= PAGE_BYTE_LIMIT);
  assert.ok(elapsed < 100, `first page took ${elapsed} ms`);

  const older = await api.getBlocks(conversationId, first.value.next_before);

  assert.ok(older.kind === "ok");
  assert.ok((older.value.blocks[0]?.ordinal ?? 0) < (first.value.blocks.at(-1)?.ordinal ?? 0));
});

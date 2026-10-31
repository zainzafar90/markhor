import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/markhor-api.ts";
import type { BlockPage } from "../contract/run/block-contract.ts";
import { createTranscriptStore } from "../transcript/store/transcript-store.ts";
import { createFindStore } from "./find-store.ts";
import { loadFindTarget } from "./find-reveal-load.ts";

function page(ordinal: number): ApiResult<BlockPage> {
  return {
    kind: "ok",
    status: 200,
    value: {
      environment_id: "env",
      journal_generation: 1,
      seq: 1,
      next_before: null,
      blocks: [
        {
          block_id: `txt:${ordinal}`,
          ordinal,
          command_id: null,
          run_id: null,
          kind: "assistant_text",
          text: "queue",
        },
      ],
    },
  };
}

async function setup() {
  const pending = new Map<
    number | null,
    ReturnType<typeof Promise.withResolvers<ApiResult<BlockPage>>>
  >();
  const store = createTranscriptStore("chat", {
    getBlocks: (_id, before) => {
      const reply = Promise.withResolvers<ApiResult<BlockPage>>();

      pending.set(before, reply);
      return reply.promise;
    },
    onUnauthorized: () => assert.fail("unexpected 401"),
  });
  const find = createFindStore("chat", store.blocks, {
    api: {
      findInChat: async (_id, query) => ({
        kind: "ok",
        status: 200,
        value: {
          environment_id: "env",
          query,
          ordinals: [10, 100],
          counts: [1, 1],
          newest_ordinal: 200,
          truncated: false,
        },
      }),
    },
    onUnauthorized: () => assert.fail("unexpected 401"),
    debounceMs: 0,
    retryMs: 0,
  });

  find.open();
  find.setQuery("queue");
  await new Promise((resolve) => setTimeout(resolve, 0));
  find.step(1);

  const target = find.target();

  assert.ok(target);
  return { store, find, target, pending };
}

test("a superseded jump cannot remove a valid hit from the newer page", async () => {
  const { store, find, target, pending } = await setup();
  const first = loadFindTarget(find, store, target);

  find.step(1);

  const next = find.target();

  assert.ok(next);
  const second = loadFindTarget(find, store, next);

  pending.get(150)?.resolve(page(100));
  await second;
  pending.get(60)?.resolve(page(10));
  await first;
  assert.deepEqual(find.view().list.ordinals, [10, 100]);
  assert.deepEqual(find.target(), next);
  find.dispose();
  store.dispose();
});

test("a completion from an earlier query cannot drop the current query's hit", async () => {
  const { store, find, target, pending } = await setup();
  const first = loadFindTarget(find, store, target);

  find.setQuery("turn");
  await new Promise((resolve) => setTimeout(resolve, 0));
  pending.get(60)?.resolve(page(5));
  await first;

  assert.deepEqual(find.view().list.ordinals, [10, 100]);
  find.dispose();
  store.dispose();
});

test("an authoritative missing target is dropped but a failed load keeps it", async () => {
  const { store, find, target, pending } = await setup();
  const failed = loadFindTarget(find, store, target);

  pending.get(60)?.resolve({ kind: "unknown", reason: "offline" });
  await failed;
  assert.equal(find.view().list.total, 2);

  const missing = loadFindTarget(find, store, target);

  pending.get(60)?.resolve(page(5));
  await missing;
  assert.deepEqual(find.view().list.ordinals, [100]);
  find.dispose();
  store.dispose();
});

import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block, BlockPage } from "../../contract/run/block-contract.ts";
import type { ApiResult } from "../../api/markhor-api.ts";
import { createTranscriptStore } from "./transcript-store.ts";

function reply(ordinal: number): Block {
  return {
    block_id: `txt:${ordinal}`,
    ordinal,
    command_id: null,
    run_id: null,
    kind: "assistant_text",
    text: "x".repeat(140_000),
  };
}

function boundedPage(blocks: Block[], before: number | null): ApiResult<BlockPage> {
  const candidates = blocks
    .filter((block) => before === null || block.ordinal < before)
    .toSorted((a, b) => b.ordinal - a.ordinal);
  const fitted: Block[] = [];
  let bytes = 0;

  for (const block of candidates) {
    const size = Buffer.byteLength(JSON.stringify(block)) + 1;

    if (fitted.length > 0 && bytes + size > 256 * 1024 - 1024) {
      break;
    }

    fitted.push(block);
    bytes += size;
  }

  return {
    kind: "ok",
    status: 200,
    value: {
      environment_id: "env",
      journal_generation: 1,
      seq: 1,
      blocks: fitted,
      next_before: fitted.length < candidates.length ? (fitted.at(-1)?.ordinal ?? null) : null,
    },
  };
}

test("byte-limited jump pages reach the target without enlarging a page", async () => {
  const blocks = [10, 20, 30, 40, 50, 60].map(reply);
  const befores: (number | null)[] = [];
  const store = createTranscriptStore("chat", {
    getBlocks: async (_id, before) => {
      befores.push(before);
      const result = boundedPage(blocks, before);

      assert.ok(result.kind === "ok");
      assert.ok(Buffer.byteLength(JSON.stringify(result.value)) < 256 * 1024);
      return result;
    },
    onUnauthorized: () => assert.fail("unexpected 401"),
  });

  await store.loadAround(10);
  assert.ok(store.blocks.get("txt:10"), "a cutoff above the target is not deletion");
  assert.ok(befores.length <= 2, "fallback starts at the target rather than walking the suffix");

  await store.jumpTo({ blockId: "txt:20", ordinal: 20 });
  assert.ok(store.blocks.get("txt:20"));
  assert.equal(store.focus(), "txt:20");
  store.dispose();
});

test("a superseded page is reported separately from an authoritative missing target", async () => {
  const first = Promise.withResolvers<ApiResult<BlockPage>>();
  const second = Promise.withResolvers<ApiResult<BlockPage>>();
  const store = createTranscriptStore("chat", {
    getBlocks: (_id, before) => (before === 60 ? first.promise : second.promise),
    onUnauthorized: () => assert.fail("unexpected 401"),
  });
  const old = store.loadAround(10);
  const current = store.loadAround(100);

  second.resolve(boundedPage([reply(100)], 150));
  assert.equal(await current, "applied");
  first.resolve(boundedPage([reply(5)], 60));
  assert.equal(await old, "superseded");
  store.dispose();
});

test("a failed target fallback reports failure instead of absence", async () => {
  let calls = 0;
  const store = createTranscriptStore("chat", {
    getBlocks: async () => {
      calls += 1;
      return calls === 1
        ? boundedPage([reply(50), reply(40), reply(5)], 60)
        : { kind: "unknown", reason: "offline" };
    },
    onUnauthorized: () => assert.fail("unexpected 401"),
  });

  assert.equal(await store.loadAround(10), "failed");
  assert.equal(calls, 2);
  assert.deepEqual(store.phase(), {
    kind: "error",
    message: "No reply from this server. It may have gone through; check before trying again.",
  });
  store.dispose();
});

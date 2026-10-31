import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { createBlockIndex } from "../../transcript/store/transcript-blocks.ts";
import { earlierPrompt } from "./prompt-history-load.ts";

function user(ordinal: number): Block {
  return {
    kind: "user_text",
    block_id: `b${ordinal}`,
    ordinal,
    command_id: null,
    run_id: null,
    text: `prompt ${ordinal}`,
    status: "completed",
    recovery: null,
  };
}

test("history loads an older page at the oldest loaded prompt", async () => {
  const blocks = createBlockIndex();

  blocks.replaceAll([user(2)]);

  const store = {
    blocks,
    phase: () =>
      ({ kind: "ready", hasOlder: true, older: { kind: "idle" }, window: "latest" }) as const,
    loadOlder: async () => {
      blocks.prepend([user(1)]);
    },
  };
  const next = await earlierPrompt(store, { id: "b2", shown: "prompt 2" }, () => false);

  assert.deepEqual(next, { kind: "show", cursor: { id: "b1", shown: "prompt 1" } });
});

test("a changed draft cancels a pending older recall", async () => {
  const blocks = createBlockIndex();
  let cancelled = false;

  blocks.replaceAll([user(2)]);

  const store = {
    blocks,
    phase: () =>
      ({ kind: "ready", hasOlder: true, older: { kind: "idle" }, window: "latest" }) as const,
    loadOlder: async () => {
      blocks.prepend([user(1)]);
      cancelled = true;
    },
  };

  assert.deepEqual(await earlierPrompt(store, { id: "b2", shown: "prompt 2" }, () => cancelled), {
    kind: "stay",
  });
  assert.equal(cancelled, true);
});

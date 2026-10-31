import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../contract/run/block-contract.ts";
import type { RewindPreview } from "../contract/transfer/rewind-contract.ts";
import { createBlockIndex } from "../transcript/store/transcript-blocks.ts";
import { prepareRewind } from "./rewind-preview.ts";

function prompt(ordinal: number): Block {
  return {
    block_id: `cmd:${ordinal}`,
    ordinal,
    command_id: `c${ordinal}`,
    run_id: `r${ordinal}`,
    kind: "user_text",
    text: "prompt",
    status: "completed",
    recovery: null,
  };
}

test("confirmation keeps the preview baseline when another device adds a turn", async () => {
  const blocks = createBlockIndex();
  const preview: RewindPreview = {
    environment_id: "e",
    run_id: "r1",
    ordinal: 1,
    turns: 2,
    chat: { state: "available" },
    files: { state: "unavailable", reason: "not saved" },
  };

  blocks.replaceAll([prompt(1), prompt(3)]);

  const prepared = await prepareRewind(blocks, async () => preview);

  blocks.upsert([prompt(7)]);
  assert.equal(blocks.newestUserOrdinal(), 7);
  assert.equal(
    prepared.expected,
    3,
    "the stale request must be rejected against the displayed baseline",
  );
  assert.equal(prepared.preview.turns, 2);
});

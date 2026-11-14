import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { createBlockIndex } from "../store/transcript-blocks.ts";
import { newestTurnBlock } from "./newest-turn-block.ts";

const user = (ordinal: number): Block => ({
  block_id: `u${ordinal}`,
  ordinal,
  command_id: `u${ordinal}`,
  run_id: null,
  kind: "user_text",
  text: "hi",
  status: "queued",
  recovery: null,
});

const reply: Block = {
  block_id: "r",
  ordinal: 2,
  command_id: null,
  run_id: "run",
  kind: "assistant_text",
  text: "a",
};

test("queued rows after the reply are skipped", () => {
  const blocks = createBlockIndex();

  blocks.upsert([user(1), reply, user(3)]);
  assert.equal(newestTurnBlock(blocks)?.block_id, "r");
});

test("only user rows means no turn block", () => {
  const blocks = createBlockIndex();

  blocks.upsert([user(1)]);
  assert.equal(newestTurnBlock(blocks), undefined);
});

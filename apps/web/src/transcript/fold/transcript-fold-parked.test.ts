import assert from "node:assert/strict";
import { test } from "node:test";

import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import { createBlockIndex } from "../store/transcript-blocks.ts";
import { foldEvent } from "./transcript-fold.ts";

const BLOCK = "wake:01920000-0000-7000-8000-00000000c001:15";

function parked(text: string): MarkhorEvent {
  return {
    environment_id: "e",
    journal_generation: 1,
    seq: 15,
    conversation_id: "c",
    run_id: null,
    command_id: null,
    at: "2026-10-25T00:00:00Z",
    type: "conversation.parked_reply",
    data: { block_id: BLOCK, text },
  };
}

test("a parked agent's own reply is its own assistant block, outside any run", () => {
  const blocks = createBlockIndex();

  blocks.upsert(foldEvent(parked("The background task finished."), blocks));

  assert.deepEqual(blocks.get(BLOCK), {
    block_id: BLOCK,
    ordinal: 1,
    command_id: null,
    run_id: null,
    kind: "assistant_text",
    text: "The background task finished.",
  });
});

test("a replayed parked reply is ignored, never appended twice", () => {
  const blocks = createBlockIndex();

  blocks.upsert(foldEvent(parked("done"), blocks));

  assert.deepEqual(foldEvent(parked("done"), blocks), []);
  assert.equal(blocks.order().length, 1);
});

test("a parked agent's tool call is a notice block, outside any run", () => {
  const blocks = createBlockIndex();
  const event: MarkhorEvent = {
    ...parked(""),
    type: "conversation.parked_tool",
    data: { block_id: BLOCK, text: "Used Bash: ls" },
  };

  blocks.upsert(foldEvent(event, blocks));

  assert.deepEqual(blocks.get(BLOCK), {
    block_id: BLOCK,
    ordinal: 1,
    command_id: null,
    run_id: null,
    kind: "notice",
    text: "Used Bash: ls",
  });
  assert.deepEqual(foldEvent(event, blocks), []);
});

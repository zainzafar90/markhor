import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import { createBlockIndex } from "../store/transcript-blocks.ts";
import { foldEvent } from "./transcript-fold.ts";

const ACCEPTED_AT = "2026-10-25T09:30:00.000Z";

function base(): Omit<MarkhorEvent, "type" | "data"> {
  return {
    environment_id: "e",
    journal_generation: 1,
    seq: 1,
    conversation_id: "c",
    run_id: null,
    command_id: null,
    at: "2026-10-25T09:31:00.000Z",
  };
}

function bookmarkEvent(blockId: string, bookmarked: boolean): MarkhorEvent {
  return { ...base(), type: "message.bookmarked", data: { block_id: blockId, bookmarked } };
}

function userBlock(extra: Partial<Extract<Block, { kind: "user_text" }>> = {}): Block {
  return {
    block_id: "cmd:a",
    ordinal: 1,
    command_id: "a",
    run_id: null,
    kind: "user_text",
    text: "hello",
    status: "completed",
    recovery: null,
    ...extra,
  };
}

test("an accepted message takes its send time from the receipt, not the event clock", () => {
  const blocks = createBlockIndex();
  const event: MarkhorEvent = {
    ...base(),
    command_id: "a",
    type: "command.accepted",
    data: {
      command_id: "a",
      conversation_id: "c",
      kind: "queue_next",
      fingerprint: "f",
      queue_position: 0,
      seq: 1,
      revision: 1,
      accepted_at: ACCEPTED_AT,
      settings_snapshot: { harness: "claude", model: "default", cwd: "/tmp" },
      text: "hello",
    },
  };
  const [block] = foldEvent(event, blocks);

  assert.equal(block?.kind === "user_text" ? block.sent_at : null, ACCEPTED_AT);
});

test("a bookmark event marks the user message and the unmark clears the flag", () => {
  const blocks = createBlockIndex();

  blocks.upsert([userBlock()]);

  const [marked] = foldEvent(bookmarkEvent("cmd:a", true), blocks);

  assert.equal(marked?.kind === "user_text" ? marked.bookmarked : null, true);

  blocks.upsert(marked ? [marked] : []);

  const [cleared] = foldEvent(bookmarkEvent("cmd:a", false), blocks);

  assert.equal(cleared !== undefined && "bookmarked" in cleared, false);
});

test("a bookmark for a message that is not loaded changes nothing", () => {
  const blocks = createBlockIndex();

  assert.deepEqual(foldEvent(bookmarkEvent("cmd:missing", true), blocks), []);
});

test("an event that repeats the current state does not touch the block", () => {
  const blocks = createBlockIndex();

  blocks.upsert([userBlock({ bookmarked: true })]);

  assert.deepEqual(foldEvent(bookmarkEvent("cmd:a", true), blocks), []);
});

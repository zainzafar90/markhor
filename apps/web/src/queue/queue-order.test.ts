import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../contract/run/block-contract.ts";
import type { CommandStatus } from "../contract/run/command-contract.ts";
import { createBlockIndex } from "../transcript/store/transcript-blocks.ts";
import { foldEvent } from "../transcript/fold/transcript-fold.ts";
import { moveTarget, queuedKey } from "./queue-order.ts";

function user(id: string, ordinal: number, status: CommandStatus): Block {
  return {
    block_id: `cmd:${id}`,
    ordinal,
    command_id: id,
    run_id: null,
    kind: "user_text",
    text: id,
    status,
    recovery: null,
  };
}

test("moving up targets the one above; moving down skips the one below", () => {
  const order = ["a", "b", "c"];

  assert.deepEqual(moveTarget(order, "b", -1), { before: "a" });
  assert.deepEqual(moveTarget(order, "a", 1), { before: "c" });
  assert.deepEqual(moveTarget(order, "b", 1), { before: null });
  assert.equal(moveTarget(order, "a", -1), null, "already first");
  assert.equal(moveTarget(order, "c", 1), null, "already last");
});

test("a reorder event swaps the queued rows and an edit changes the text", () => {
  const index = createBlockIndex();
  const envelope = {
    environment_id: "e",
    journal_generation: 1,
    seq: 9,
    conversation_id: "c",
    run_id: null,
    command_id: "b",
    at: "2026-10-25T00:00:00Z",
  };

  index.replaceAll([user("r", 1, "running"), user("a", 2, "queued"), user("b", 3, "queued")]);
  index.upsert(
    foldEvent(
      {
        ...envelope,
        type: "queue.reordered",
        data: {
          moves: [
            { command_id: "b", queue_position: 2, ordinal: 2 },
            { command_id: "a", queue_position: 3, ordinal: 3 },
          ],
        },
      },
      index,
    ),
  );
  index.upsert(foldEvent({ ...envelope, type: "command.edited", data: { text: "b2" } }, index));

  const edited = index.get("cmd:b");

  assert.equal(queuedKey(index), "b a");
  assert.ok(edited?.kind === "user_text" && edited.text === "b2");
});

import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import { foldTurns, groupPartition } from "../fold/turn-fold.ts";
import { foldEvent } from "../fold/transcript-fold.ts";
import { createBlockIndex } from "../store/transcript-blocks.ts";
import { groupSlots } from "../tool/tool-groups.ts";

const FIRST = "01920000-0000-7000-8000-00000000b0b1";
const SECOND = "01920000-0000-7000-8000-00000000b0b2";

function step(runId: string, toolId: string, ordinal: number): Block {
  return {
    block_id: `tool:${runId}:${toolId}`,
    ordinal,
    command_id: null,
    run_id: runId,
    kind: "tool",
    tool_id: toolId,
    name: "Read",
    input_preview: '{"file_path":"/tmp/a.png"}',
    input_blob_id: null,
    is_error: false,
    output_preview: "",
    blob_id: null,
  };
}

test("a burst's steps fold into one group and the next burst starts its own", () => {
  const blocks = [step(FIRST, "t1", 1), step(FIRST, "t2", 2), step(SECOND, "t1", 3)];
  const byId = new Map(blocks.map((block) => [block.block_id, block]));
  const order = blocks.map((block) => block.block_id);
  const turns = foldTurns(order, byId, "folded");
  const slots = groupSlots(
    order,
    () => false,
    (id) => groupPartition(id, byId.get(id), turns),
  );

  assert.equal(turns.work.size, 0);
  assert.deepEqual(slots.get(order[0] ?? ""), {
    kind: "head",
    members: [order[0], order[1]],
    atEnd: false,
  });
  assert.equal(slots.get(order[2] ?? ""), undefined);
});

test("a burst tool call with no command becomes a tool block keyed by its burst", () => {
  const index = createBlockIndex();
  const event: MarkhorEvent = {
    environment_id: "e",
    journal_generation: 1,
    seq: 21,
    conversation_id: "c",
    run_id: FIRST,
    command_id: null,
    at: "2026-11-14T03:10:00Z",
    type: "run.tool_call",
    data: { tool_id: "t1", name: "Read", input_preview: "{}", input_blob_id: null },
  };
  const [block] = foldEvent(event, index);

  assert.equal(block?.block_id, `tool:${FIRST}:t1`);
  assert.equal(block?.command_id, null);
  assert.equal(block?.run_id, FIRST);
});

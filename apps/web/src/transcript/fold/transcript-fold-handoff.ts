import type { Block } from "../../contract/run/block-contract.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import type { BlockIndex } from "../store/transcript-blocks.ts";

type FoldLookup = Pick<BlockIndex, "get" | "nextOrdinal">;

export function foldHandoff(
  event: Extract<MarkhorEvent, { type: "run.handoff" }>,
  lookup: FoldLookup,
): Block[] {
  const { block_id, ...facts } = event.data;

  if (lookup.get(block_id)) {
    return [];
  }

  const block: Block = {
    block_id,
    ordinal: lookup.nextOrdinal(),
    command_id: event.command_id,
    run_id: null,
    kind: "agent_switch",
    ...facts,
  };

  return [block];
}

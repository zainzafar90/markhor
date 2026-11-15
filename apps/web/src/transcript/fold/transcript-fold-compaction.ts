import type { Block } from "../../contract/run/block-contract.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import type { BlockIndex } from "../store/transcript-blocks.ts";

type FoldLookup = Pick<BlockIndex, "get" | "nextOrdinal">;

/* same block the server writes for run.compacted */
export function foldCompacted(
  event: Extract<MarkhorEvent, { type: "run.compacted" }>,
  lookup: FoldLookup,
): Block[] {
  const { block_id, before_tokens, after_tokens, trigger } = event.data;

  if (lookup.get(block_id)) {
    return [];
  }

  const block: Block = {
    block_id,
    ordinal: lookup.nextOrdinal(),
    command_id: event.command_id,
    run_id: event.run_id,
    kind: "compaction",
    before_tokens,
    after_tokens,
    ...(trigger === undefined ? {} : { trigger }),
  };

  return [block];
}

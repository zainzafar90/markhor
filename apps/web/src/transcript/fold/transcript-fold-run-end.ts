import type { Block } from "../../contract/run/block-contract.ts";
import { runStatusBlockId } from "../../contract/run/block-ids.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import type { BlockIndex } from "../store/transcript-blocks.ts";

type FoldLookup = Pick<BlockIndex, "get" | "nextOrdinal">;

function placed(event: MarkhorEvent, lookup: FoldLookup, blockId: string): Omit<Block, "kind"> {
  return {
    block_id: blockId,
    ordinal: lookup.nextOrdinal(),
    command_id: event.command_id,
    run_id: event.run_id,
  };
}

/* same run_status block the server writes */
export function foldEnded(
  event: Extract<MarkhorEvent, { type: "run.ended" }>,
  lookup: FoldLookup,
): Block[] {
  const blockId = runStatusBlockId(event.run_id ?? "");

  if (lookup.get(blockId)) {
    return [];
  }

  return [{ ...placed(event, lookup, blockId), kind: "run_status", ...event.data }];
}

export function foldNotice(
  event: Extract<MarkhorEvent, { type: "run.notice" }>,
  lookup: FoldLookup,
): Block[] {
  const { block_id, text } = event.data;

  if (lookup.get(block_id)) {
    return [];
  }

  return [{ ...placed(event, lookup, block_id), kind: "notice", text }];
}

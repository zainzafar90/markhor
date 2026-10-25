import type { Block } from "../contract/block-contract.ts";
import { userBlockId } from "../contract/block-ids.ts";
import type { ZenroEvent } from "../contract/event-contract.ts";
import type { BlockIndex } from "./transcript-blocks.ts";

type FoldLookup = Pick<BlockIndex, "get" | "nextOrdinal">;

export function foldAccepted(
  event: Extract<ZenroEvent, { type: "command.accepted" }>,
  lookup: FoldLookup,
): Block[] {
  const receipt = event.data;
  const blockId = userBlockId(receipt.command_id);

  if (receipt.kind !== "queue_next" || lookup.get(blockId)) {
    return [];
  }

  const block: Block = {
    block_id: blockId,
    ordinal: lookup.nextOrdinal(),
    command_id: receipt.command_id,
    run_id: null,
    kind: "user_text",
    text: receipt.text,
    status: "queued",
    recovery: null,
  };

  return [block];
}

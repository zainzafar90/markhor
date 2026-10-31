import type { Block } from "../../contract/run/block-contract.ts";
import { userBlockId } from "../../contract/run/block-ids.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import type { BlockIndex } from "../store/transcript-blocks.ts";

type FoldLookup = Pick<BlockIndex, "get">;

type QueueEvent = Extract<MarkhorEvent, { type: "command.edited" | "queue.reordered" }>;

type UserBlock = Extract<Block, { kind: "user_text" }>;

function queuedBlock(lookup: FoldLookup, commandId: string | null): UserBlock | null {
  const block = commandId === null ? undefined : lookup.get(userBlockId(commandId));

  return block?.kind === "user_text" ? block : null;
}

/* the server swaps ordinals among queued messages */
export function foldQueueEdit(event: QueueEvent, lookup: FoldLookup): Block[] {
  if (event.type === "command.edited") {
    const block = queuedBlock(lookup, event.command_id);

    return block === null ? [] : [{ ...block, text: event.data.text }];
  }

  return event.data.moves.flatMap((move) => {
    const block = queuedBlock(lookup, move.command_id);

    return block === null ? [] : [{ ...block, ordinal: move.ordinal }];
  });
}

import type { Block } from "../../contract/run/block-contract.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import type { BlockIndex } from "../store/transcript-blocks.ts";

type FoldLookup = Pick<BlockIndex, "get" | "nextOrdinal">;

/* same block the server writes; it was already sent */
export function foldImported(
  event: Extract<MarkhorEvent, { type: "conversation.message_imported" }>,
  lookup: FoldLookup,
): Block[] {
  const { block_id, role, text } = event.data;

  if (lookup.get(block_id)) {
    return [];
  }

  const base = { block_id, ordinal: lookup.nextOrdinal(), command_id: null, run_id: null };

  if (role === "user") {
    return [{ ...base, kind: "user_text", text, status: "completed", recovery: null }];
  }

  return [{ ...base, kind: "assistant_text", text }];
}

import type { Block } from "../../contract/run/block-contract.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import type { BlockIndex } from "../store/transcript-blocks.ts";

export function foldFolderChanged(
  event: Extract<MarkhorEvent, { type: "conversation.folder_changed" }>,
  lookup: Pick<BlockIndex, "get" | "nextOrdinal">,
): Block[] {
  const blockId = `folder:${event.seq}`;

  if (lookup.get(blockId)) {
    return [];
  }

  return [
    {
      block_id: blockId,
      ordinal: lookup.nextOrdinal(),
      command_id: null,
      run_id: null,
      kind: "notice",
      text: `Moved from ${event.data.previous_cwd} to ${event.data.cwd}`,
    },
  ];
}

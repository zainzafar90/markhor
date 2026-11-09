import type { Block } from "../../contract/run/block-contract.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import type { BlockIndex } from "../store/transcript-blocks.ts";

type RewoundEvent = Extract<MarkhorEvent, { type: "conversation.rewound" }>;
type UndoneEvent = Extract<MarkhorEvent, { type: "conversation.rewind_undone" }>;

type Lookup = Pick<BlockIndex, "from" | "rewoundBy">;

function staysShown(block: Block): boolean {
  return block.kind === "user_text" && block.status === "queued";
}

/* the server's rule, applied to the loaded blocks */
export function foldRewound(event: RewoundEvent, lookup: Lookup): Block[] {
  const { rewind_id: rewindId, from_ordinal: from } = event.data;

  return lookup
    .from(from)
    .filter((block) => block.rewound === undefined && !staysShown(block))
    .map((block) => ({ ...block, rewound: rewindId }));
}

/* absent not null; matches server omission */
export function foldRewindUndone(event: UndoneEvent, lookup: Lookup): Block[] {
  return lookup.rewoundBy(event.data.rewind_id).map((block) => {
    const { rewound: _shown, ...rest } = block;

    return rest;
  });
}

/* shown in the chat when boot repair cancels a rewind */
export const REWIND_INTERRUPTED_TEXT = "Rewind interrupted. Your files were put back as they were.";

export function foldRewindInterrupted(
  event: Extract<MarkhorEvent, { type: "conversation.rewind_interrupted" }>,
  lookup: Pick<BlockIndex, "get" | "nextOrdinal">,
): Block[] {
  const blockId = `rewind-interrupted:${event.seq}`;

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
      text: REWIND_INTERRUPTED_TEXT,
    },
  ];
}

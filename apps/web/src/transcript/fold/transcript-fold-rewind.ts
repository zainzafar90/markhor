import type { Block } from "../../contract/run/block-contract.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import type { BlockIndex } from "../store/transcript-blocks.ts";

type RewoundEvent = Extract<MarkhorEvent, { type: "conversation.rewound" }>;
type UndoneEvent = Extract<MarkhorEvent, { type: "conversation.rewind_undone" }>;

type Lookup = Pick<BlockIndex, "from" | "rewoundBy">;

/* queued messages stay shown and run after the cut */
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

/* absent, not null: the server omits it the same way */
export function foldRewindUndone(event: UndoneEvent, lookup: Lookup): Block[] {
  return lookup.rewoundBy(event.data.rewind_id).map((block) => {
    const { rewound: _shown, ...rest } = block;

    return rest;
  });
}

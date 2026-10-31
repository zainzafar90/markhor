import type { Block } from "../../contract/run/block-contract.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import type { BlockIndex } from "../store/transcript-blocks.ts";

type BookmarkEvent = Extract<MarkhorEvent, { type: "message.bookmarked" }>;

/* absent, not false: the server omits it the same way */
export function foldBookmarked(event: BookmarkEvent, lookup: Pick<BlockIndex, "get">): Block[] {
  const block = lookup.get(event.data.block_id);

  if (block?.kind !== "user_text" || (block.bookmarked === true) === event.data.bookmarked) {
    return [];
  }

  if (event.data.bookmarked) {
    return [{ ...block, bookmarked: true }];
  }

  const { bookmarked: _removed, ...rest } = block;

  return [rest];
}

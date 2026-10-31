import type { BookmarkEntry } from "../contract/conversation/bookmark-contract.ts";
import { paletteItem, type PaletteItem } from "./palette-item.ts";

/* a bookmark opens like a message hit: same jump, same owner check */
export function bookmarkItems(
  entries: readonly BookmarkEntry[],
  envKey: string,
  conversationId: string,
): PaletteItem[] {
  return entries.map((entry) =>
    paletteItem(`bookmark:${conversationId}:${entry.block_id}`, entry.prompt, [], {
      kind: "hit",
      envKey,
      hit: {
        conversation_id: conversationId,
        block_id: entry.block_id,
        ordinal: entry.ordinal,
        kind: "user_text",
        snippet: entry.prompt,
      },
    }),
  );
}

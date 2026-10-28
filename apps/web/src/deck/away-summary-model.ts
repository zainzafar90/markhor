import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import { slotKey } from "./deck-model.ts";
import type { AwayEntry } from "./away-changes.ts";

const MAX_CHARS = 140;

/* the agent's last words as one trimmed line; null: it said nothing */
export function changeLine(text: string | null): string | null {
  const line = text
    ?.split("\n")
    .map((part) => part.trim())
    .find((part) => part !== "");

  if (line === undefined) {
    return null;
  }

  return line.length <= MAX_CHARS ? line : `${line.slice(0, MAX_CHARS - 1).trimEnd()}…`;
}

export type AwayItem = { entry: AwayEntry; row: ChatRow };

/* entries whose chat is still known, in the walk order */
export function awayItems(entries: readonly AwayEntry[], rows: readonly ChatRow[]): AwayItem[] {
  const byKey = new Map(rows.map((row) => [slotKey(row), row]));

  return entries.flatMap((entry) => {
    const row = byKey.get(entry.key);

    return row === undefined ? [] : [{ entry, row }];
  });
}

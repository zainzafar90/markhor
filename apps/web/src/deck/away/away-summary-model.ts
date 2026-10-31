import { defaultRangeExtractor, type Range } from "@tanstack/react-virtual";

import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { slotKey } from "../state/deck-model.ts";
import type { AwayEntry } from "./away-changes.ts";
import type { DeckAsk } from "../card/deck-ask.ts";

const MAX_CHARS = 140;

export function awayRowText(ask: DeckAsk | null, agent: string | null): string {
  return ask?.summary ?? changeLine(agent) ?? "No new words yet.";
}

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

export function awayListOptions(
  items: readonly AwayItem[],
  focused: number | null = null,
): {
  count: number;
  getItemKey(index: number): string | number;
  estimateSize(): number;
  overscan: number;
  rangeExtractor(range: Range): number[];
} {
  return {
    count: items.length,
    getItemKey: (index) => items[index]?.entry.key ?? index,
    estimateSize: () => 100,
    overscan: 0,
    rangeExtractor: (range) => {
      const visible = defaultRangeExtractor(range);

      if (focused === null) {
        return visible;
      }

      const adjacent = [focused - 1, focused, focused + 1].filter(
        (index) => index >= 0 && index < items.length,
      );

      return [...new Set([...visible, ...adjacent])].toSorted((left, right) => left - right);
    },
  };
}

/* entries whose chat is still known, in the walk order */
export function awayItems(entries: readonly AwayEntry[], rows: readonly ChatRow[]): AwayItem[] {
  const byKey = new Map(rows.map((row) => [slotKey(row), row]));

  return entries.flatMap((entry) => {
    const row = byKey.get(entry.key);

    return row === undefined ? [] : [{ entry, row }];
  });
}

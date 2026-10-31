import {
  summaryRows,
  type ChatRow,
  type EnvSnapshot,
} from "../../conversations/sidebar-chat-rows.ts";
import { buildDeck, type Deck } from "./deck-model.ts";

export type DeckState = {
  rows: readonly ChatRow[];
  deck: Deck;
  /* the order ⌘1–⌘6 walk */
  chatIds: string[];
  waits: ReadonlyMap<string, number>;
};

export function deckState(
  index: { envs: readonly EnvSnapshot[] },
  slots: readonly string[],
  now: number,
  waits: ReadonlyMap<string, number>,
  shown: boolean,
): DeckState | null {
  if (!shown) {
    return null;
  }

  const rows = index.envs.flatMap((env) => summaryRows(env, now));
  const deck = buildDeck(rows, slots, now);

  return { rows, deck, chatIds: deck.cards.map((card) => card.id), waits };
}

import { useMemo } from "react";

import { summaryRows, type ChatRow } from "../conversations/sidebar-chat-rows.ts";
import type { SidebarModel } from "../shell/use-sidebar-model.ts";
import { useActionHotkey } from "../shortcuts/use-action-hotkey.ts";
import { buildDeck, type Deck } from "./deck-model.ts";
import { nextUp } from "./deck-next-up.ts";
import { useDeckSlots } from "./deck-slots-store.ts";

export type DeckState = {
  rows: readonly ChatRow[];
  deck: Deck;
  /* the order ⌘1–⌘6 walk */
  chatIds: string[];
};

/* null where the deck is not shown */
export function useDeckState(sidebar: SidebarModel, shown: boolean): DeckState | null {
  const slots = useDeckSlots();
  const { index, now } = sidebar;
  const rows = useMemo(() => index.envs.flatMap((env) => summaryRows(env, now)), [index.envs, now]);
  const deck = useMemo(() => buildDeck(rows, slots, now), [rows, slots, now]);
  const chatIds = useMemo(() => deck.cards.map((card) => card.id), [deck]);

  return useMemo(() => (shown ? { rows, deck, chatIds } : null), [shown, rows, deck, chatIds]);
}

/* null deck: not shown, so the key is left alone */
export function useNextUpHotkey(
  deck: DeckState | null,
  selected: string | null,
  open: (id: string) => void,
): void {
  useActionHotkey(
    "chat.next-up",
    deck === null
      ? null
      : () => {
          const target = nextUp(deck.rows, selected);

          if (target !== null) {
            open(target.id);
          }
        },
    { capture: true },
  );
}

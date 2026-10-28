import { useEffect, useMemo, useState } from "react";

import { summaryRows, type ChatRow } from "../conversations/sidebar-chat-rows.ts";
import type { SidebarModel } from "../shell/use-sidebar-model.ts";
import { useActionHotkey } from "../shortcuts/use-action-hotkey.ts";
import { buildDeck, slotKey, type Deck } from "./deck-model.ts";
import { walkAway } from "./away-store.ts";
import { nextUp, observeWaits } from "./deck-next-up.ts";
import { rememberDeckSlots, useDeckSlots } from "./deck-slots-store.ts";
import { useAwayWatch } from "./use-away.ts";

export type DeckState = {
  rows: readonly ChatRow[];
  deck: Deck;
  /* the order ⌘1–⌘6 walk */
  chatIds: string[];
  waits: ReadonlyMap<string, number>;
};

/* null where the deck is not shown */
export function useDeckState(sidebar: SidebarModel, shown: boolean): DeckState | null {
  const slots = useDeckSlots();
  const [waits] = useState(() => new Map<string, number>());
  const { index, now } = sidebar;
  const rows = useMemo(
    () => (shown ? index.envs.flatMap((env) => summaryRows(env, now)) : []),
    [shown, index, now],
  );
  const deck = useMemo(
    () => (shown ? buildDeck(rows, slots, now) : { cards: [], shelf: [] }),
    [shown, rows, slots, now],
  );
  const chatIds = useMemo(() => (shown ? deck.cards.map((card) => card.id) : []), [shown, deck]);

  useAwayWatch(rows, shown);

  useEffect(() => {
    if (!shown) {
      return;
    }

    rememberDeckSlots(deck.cards.map(slotKey));
    observeWaits(rows, waits);
  }, [shown, deck, rows, now, waits]);

  return useMemo(
    () => (shown ? { rows, deck, chatIds, waits } : null),
    [shown, rows, deck, chatIds, waits],
  );
}

export function catchUp(selected: string | null, open: (id: string) => void): boolean {
  const target = walkAway(selected);

  if (target === null) {
    return false;
  }

  open(target.id);

  return true;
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
          const target = nextUp(deck.rows, selected, deck.waits);

          if (target !== null) {
            open(target.id);
          }
        },
    { capture: true },
  );
}

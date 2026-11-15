import { useEffect, useMemo, useState } from "react";

import { useShelveRule } from "../../sidebar/shelve/use-shelve-rule.ts";
import type { SidebarModel } from "../../shell/use-sidebar-model.ts";
import { useActionHotkey } from "../../shortcuts/use-action-hotkey.ts";
import { slotKey } from "./deck-model.ts";
import { deckState, type DeckState } from "./deck-state-model.ts";

import { walkAway } from "../away/away-store.ts";
import { nextDeckChat, observeWaits } from "../card/deck-next-up.ts";
import { rememberDeckSlots, useDeckSlots } from "./deck-slots-store.ts";
import { useAwayWatch } from "../away/use-away.ts";

export type { DeckState } from "./deck-state-model.ts";

/* null where the deck is not shown */
export function useDeckState(sidebar: SidebarModel, shown: boolean): DeckState | null {
  const slots = useDeckSlots();
  const [waits] = useState(() => new Map<string, number>());
  const rule = useShelveRule();
  const { index, now } = sidebar;
  const state = useMemo(
    () => deckState(index, slots, now, waits, shown, rule),
    [shown, index, slots, now, waits, rule],
  );

  useAwayWatch(state?.rows ?? [], shown);

  /* first order waits for every machine */
  const loaded = index.envs.every((env) => env.chats !== null);

  useEffect(() => {
    if (state === null) {
      return;
    }

    if (loaded) {
      rememberDeckSlots(state.deck.cards.map(slotKey));
    }

    observeWaits(state.rows, waits);
  }, [state, waits, loaded]);

  return state;
}

export function catchUp(selected: string | null, open: (id: string) => void): boolean {
  const target = walkAway(selected);

  if (target === null) {
    return false;
  }

  open(target.id);

  return true;
}

/* null deck: hidden, so leave the key alone */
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
          const target = nextDeckChat(deck.rows, selected, deck.waits);

          if (target !== null) {
            open(target.id);
          }
        },
    { capture: true },
  );
}

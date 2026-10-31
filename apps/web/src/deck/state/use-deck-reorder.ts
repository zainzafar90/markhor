import type { DragEvent } from "react";

import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { slotKey } from "./deck-model.ts";
import { moveBefore, moveBy } from "./deck-slot-order.ts";
import { saveDeckSlots } from "./deck-slots-store.ts";

export type DeckReorder = {
  start(key: string): (event: DragEvent) => void;
  over(event: DragEvent): void;
  drop(target: string): (event: DragEvent) => void;
  move(key: string, step: 1 | -1): void;
};

function refocus(key: string): void {
  requestAnimationFrame(() => {
    document
      .querySelector<HTMLElement>(`[data-slot-key="${CSS.escape(key)}"] .deck-card-open`)
      ?.focus();
  });
}

/* the saved order is every card's key, in the order shown */
export function deckReorder(cards: readonly ChatRow[]): DeckReorder {
  const keys = cards.map(slotKey);

  return {
    start: (key) => (event) => {
      event.dataTransfer.setData("text/plain", key);
      event.dataTransfer.effectAllowed = "move";
    },
    over: (event) => {
      event.preventDefault();
      event.dataTransfer.dropEffect = "move";
    },
    drop: (target) => (event) => {
      event.preventDefault();
      saveDeckSlots(moveBefore(keys, event.dataTransfer.getData("text/plain"), target));
    },
    move: (key, step) => {
      saveDeckSlots(moveBy(keys, key, step));
      refocus(key);
    },
  };
}

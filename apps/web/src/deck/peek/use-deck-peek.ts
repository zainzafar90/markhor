import { useCallback, useEffect, useRef, useState, type RefObject } from "react";

import { peekStep, type PeekEvent, type PeekState } from "./deck-peek-model.ts";

export type PeekAnchor = { top: number; left: number };

export type DeckPeekControls = {
  state: PeekState;
  anchor: PeekAnchor | null;
  card: RefObject<HTMLElement | null>;
  /* no card means pointer is on the peek */
  enter(id: string, card?: HTMLElement): void;
  leave(): void;
  keyOpen(id: string, card: HTMLElement): void;
  close(): void;
  retain(value: { focused?: boolean; draft?: boolean }): void;
};

const GAP = 8;
const MENU_OPEN = ".deck-card-shelve[aria-expanded=true]";

function anchorOf(card: HTMLElement): PeekAnchor {
  const deck = card.closest(".deck") ?? card;

  return { top: card.getBoundingClientRect().top, left: deck.getBoundingClientRect().right + GAP };
}

export function useDeckPeek(): DeckPeekControls {
  const [state, setState] = useState<PeekState>({ kind: "closed" });
  const [anchor, setAnchor] = useState<PeekAnchor | null>(null);
  const current = useRef<PeekState>(state);
  const timer = useRef<number | undefined>(undefined);
  const card = useRef<HTMLElement | null>(null);

  const dispatch = useCallback(function run(event: PeekEvent, from?: HTMLElement): void {
    const step = peekStep(current.current, event);
    const before = current.current;
    const wasKey = before.kind === "open" && before.via === "key";

    window.clearTimeout(timer.current);
    current.current = step.state;
    setState(step.state);

    if (from !== undefined && step.state !== before) {
      card.current = from;
      setAnchor(anchorOf(from));
    }

    if (step.timer !== null) {
      timer.current = window.setTimeout(() => run({ type: "timer" }), step.timer);
    }

    if (event.type === "close" && wasKey) {
      card.current?.querySelector<HTMLElement>(".deck-card-open")?.focus();
    }
  }, []);

  useEffect(() => () => window.clearTimeout(timer.current), []);

  return {
    state,
    anchor,
    card,
    enter: (id, element) => {
      /* a card menu owns the pointer */
      if (!document.querySelector(MENU_OPEN)) {
        dispatch({ type: "enter", id }, element);
      }
    },
    leave: () => dispatch({ type: "leave" }),
    keyOpen: (id, element) => dispatch({ type: "key", id }, element),
    close: () => dispatch({ type: "close" }),
    retain: (value) => dispatch({ type: "retain", ...value }),
  };
}

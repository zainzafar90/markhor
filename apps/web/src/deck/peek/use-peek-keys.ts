import { useEffect, type RefObject } from "react";

import { IS_MAC } from "../../shortcuts/shortcut-platform.ts";
import { useLatest } from "../../ui/use-latest.ts";
import { peekAction } from "../state/deck-key-model.ts";

export type PeekKeys = {
  onOpen(): void;
  onBeside(): void;
  onShelve(): void;
  onClose(): void;
  /* null: nothing is waiting on a decision */
  onYes: (() => void) | null;
  onNo: (() => void) | null;
};

function typing(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLElement &&
    (target.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName))
  );
}

/* Y and N work only with focus in the peek */
export function usePeekKeys(
  root: RefObject<HTMLElement | null>,
  card: RefObject<HTMLElement | null>,
  keys: PeekKeys,
): void {
  const latest = useLatest(keys);

  useEffect(() => {
    const listener = (event: KeyboardEvent): void => {
      const target = document.activeElement;
      const scope = {
        peek: target !== null && (root.current?.contains(target) ?? false),
        card: target !== null && (card.current?.contains(target) ?? false),
        typing: typing(target),
      };
      const name = peekAction(event, IS_MAC, scope);
      const actions = {
        open: latest.current.onOpen,
        beside: latest.current.onBeside,
        shelve: latest.current.onShelve,
        close: latest.current.onClose,
        yes: latest.current.onYes,
        no: latest.current.onNo,
      };
      const action = name === null ? null : actions[name];

      if (action === null) {
        return;
      }

      event.preventDefault();
      action();
    };

    window.addEventListener("keydown", listener, { capture: true });

    return () => window.removeEventListener("keydown", listener, { capture: true });
  }, [latest, root, card]);
}

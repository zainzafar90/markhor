import { useEffect, type RefObject } from "react";

import { useLatest } from "../../ui/use-latest.ts";
import { isWallKey, moveWall, wallAction, type WallKey } from "./deck-wall-model.ts";

type WallKeyHandlers = {
  selected: number;
  cards: number;
  onSelect(index: number): void;
  onOpen(): void;
  onClose(): void;
};

function typing(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLElement &&
    (target.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName))
  );
}

function move(root: HTMLElement, handlers: WallKeyHandlers, key: WallKey): void {
  const index = moveWall(handlers.selected, key, handlers.cards);

  handlers.onSelect(index);
  root.querySelectorAll<HTMLElement>(".wall-tile:not([data-empty])")[index]?.focus();
}

/* arrows move, ↵ reaches the reply, ⌘O opens, Esc leaves */
export function useWallKeys(root: RefObject<HTMLElement | null>, handlers: WallKeyHandlers): void {
  const latest = useLatest(handlers);

  useEffect(() => {
    const element = root.current;

    if (element === null) {
      return;
    }

    const listener = (event: KeyboardEvent): void => {
      if (!(event.target instanceof Node) || !element.contains(event.target)) {
        return;
      }

      const current = latest.current;
      const action = wallAction(event, {
        tile:
          event.target instanceof HTMLElement && event.target.matches(".wall-tile[data-selected]"),
        typing: typing(event.target),
      });

      if (action === null) {
        return;
      }

      event.preventDefault();

      if (action === "close") {
        current.onClose();
        return;
      }

      if (action === "open") {
        current.onOpen();
        return;
      }

      if (isWallKey(action)) {
        move(element, current, action);
        return;
      }

      if (action === "reply") {
        root.current?.querySelector<HTMLInputElement>("[data-selected] input")?.focus();
      }
    };

    window.addEventListener("keydown", listener);

    return () => window.removeEventListener("keydown", listener);
  }, [latest, root]);
}

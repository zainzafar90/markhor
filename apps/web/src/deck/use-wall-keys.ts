import { useEffect, type RefObject } from "react";

import { useLatest } from "../ui/use-latest.ts";
import { isWallKey, moveWall, type WallKey } from "./deck-wall-model.ts";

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

function move(handlers: WallKeyHandlers, key: WallKey): void {
  handlers.onSelect(moveWall(handlers.selected, key, handlers.cards));
}

/* arrows move, ↵ reaches the reply, ⌘O opens, Esc leaves */
export function useWallKeys(root: RefObject<HTMLElement | null>, handlers: WallKeyHandlers): void {
  const latest = useLatest(handlers);

  useEffect(() => {
    const listener = (event: KeyboardEvent): void => {
      const current = latest.current;
      const mod = event.metaKey || event.ctrlKey;

      if (event.isComposing) {
        return;
      }

      if (event.key === "Escape") {
        event.preventDefault();
        current.onClose();
        return;
      }

      if (mod && event.key.toLowerCase() === "o") {
        event.preventDefault();
        current.onOpen();
        return;
      }

      if (typing(event.target) || mod || event.altKey) {
        return;
      }

      if (isWallKey(event.key)) {
        event.preventDefault();
        move(current, event.key);
        return;
      }

      if (event.key === "Enter") {
        event.preventDefault();
        root.current?.querySelector<HTMLInputElement>("[data-selected] input")?.focus();
      }
    };

    window.addEventListener("keydown", listener);

    return () => window.removeEventListener("keydown", listener);
  }, [latest, root]);
}

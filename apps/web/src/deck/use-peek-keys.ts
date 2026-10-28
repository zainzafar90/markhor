import { useEffect, type RefObject } from "react";

import { useLatest } from "../ui/use-latest.ts";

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

function modAction(key: string, keys: PeekKeys): (() => void) | null {
  switch (key) {
    case "o": {
      return keys.onOpen;
    }
    case "\\": {
      return keys.onBeside;
    }
    case "e": {
      return keys.onShelve;
    }
    default: {
      return null;
    }
  }
}

function plainAction(
  event: KeyboardEvent,
  keys: PeekKeys,
  root: HTMLElement | null,
): (() => void) | null {
  if (event.key === "Escape") {
    return keys.onClose;
  }

  const inside = root !== null && event.target instanceof Node && root.contains(event.target);

  if (!inside || typing(event.target) || event.altKey || event.shiftKey) {
    return null;
  }

  const key = event.key.toLowerCase();

  if (key === "y") {
    return keys.onYes;
  }

  return key === "n" ? keys.onNo : null;
}

/* Y and N work only with focus in the peek */
export function usePeekKeys(root: RefObject<HTMLElement | null>, keys: PeekKeys): void {
  const latest = useLatest(keys);

  useEffect(() => {
    const listener = (event: KeyboardEvent): void => {
      const mod = event.metaKey || event.ctrlKey;
      const action = mod
        ? modAction(event.key.toLowerCase(), latest.current)
        : plainAction(event, latest.current, root.current);

      if (action === null) {
        return;
      }

      event.preventDefault();
      action();
    };

    window.addEventListener("keydown", listener, { capture: true });

    return () => window.removeEventListener("keydown", listener, { capture: true });
  }, [latest, root]);
}

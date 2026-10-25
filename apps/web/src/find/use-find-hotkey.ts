import { useEffect } from "react";

import { IS_MAC } from "../palette/use-palette-hotkey.ts";
import { FIND_INPUT_ID } from "./find-input.tsx";
import type { FindStore } from "./find-types.ts";

type FindKey = Pick<KeyboardEvent, "key" | "metaKey" | "ctrlKey" | "altKey" | "shiftKey">;

export function isFindKey(event: FindKey, mac: boolean): boolean {
  const command = mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey;

  return command && !event.altKey && !event.shiftKey && event.key.toLowerCase() === "f";
}

/* other fields keep their own ⌘F */
export function findKeyAllowed(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) {
    return true;
  }

  const editable = target.isContentEditable || target.closest("input, textarea, select") !== null;

  return !editable || target.id === FIND_INPUT_ID || target.classList.contains("composer-input");
}

/* a fresh bar focuses itself; a second ⌘F selects the query */
export function openFind(find: FindStore): void {
  if (!find.view().open) {
    find.open();
    return;
  }

  const input = document.getElementById(FIND_INPUT_ID);

  if (input instanceof HTMLInputElement) {
    input.focus();
    input.select();
  }
}

/* ⌘F on Mac, Ctrl+F elsewhere, while a chat is open */
export function useFindHotkey(find: FindStore): void {
  useEffect(() => {
    const listener = (event: KeyboardEvent): void => {
      if (event.isComposing || !isFindKey(event, IS_MAC) || !findKeyAllowed(event.target)) {
        return;
      }

      event.preventDefault();
      openFind(find);
    };

    window.addEventListener("keydown", listener, { capture: true });
    return () => window.removeEventListener("keydown", listener, { capture: true });
  }, [find]);
}

import { useEffect } from "react";

import { useShortcutBindings } from "../shortcuts/use-shortcut-bindings.ts";
import { FIND_INPUT_ID } from "./find-input.tsx";
import { isFindKey } from "./find-keys.ts";
import type { FindStore } from "./find-types.ts";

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

/* while a chat is open */
export function useFindHotkey(find: FindStore): void {
  const { bindings } = useShortcutBindings();

  useEffect(() => {
    const listener = (event: KeyboardEvent): void => {
      if (event.isComposing || !isFindKey(event, bindings) || !findKeyAllowed(event.target)) {
        return;
      }

      event.preventDefault();
      openFind(find);
    };

    window.addEventListener("keydown", listener, { capture: true });
    return () => window.removeEventListener("keydown", listener, { capture: true });
  }, [find, bindings]);
}

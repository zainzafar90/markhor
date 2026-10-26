import { useActionHotkey } from "../shortcuts/use-action-hotkey.ts";
import { FIND_INPUT_ID } from "./find-input.tsx";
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
  useActionHotkey("find.chat", () => openFind(find), { capture: true, guard: guardFind });
}

function guardFind(event: KeyboardEvent): boolean {
  return findKeyAllowed(event.target);
}

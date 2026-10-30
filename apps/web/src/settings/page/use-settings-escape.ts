import { useEffect } from "react";

import { useLatest } from "../../ui/use-latest.ts";

function isTyping(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLInputElement ||
    target instanceof HTMLTextAreaElement ||
    target instanceof HTMLSelectElement
  );
}

/* an open menu or dialog takes its own Escape first */
function overlayOpen(): boolean {
  return document.querySelector("dialog[open], [popover]:popover-open") !== null;
}

export function useSettingsEscape(onClose: () => void): void {
  const close = useLatest(onClose);

  useEffect(() => {
    function onKey(event: KeyboardEvent): void {
      if (event.key !== "Escape" || event.defaultPrevented || isTyping(event.target)) {
        return;
      }

      if (!overlayOpen()) {
        close.current();
      }
    }

    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [close]);
}

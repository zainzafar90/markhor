import { useEffect } from "react";

import { useShortcutBindings } from "../shortcuts/use-shortcut-bindings.ts";
import { isProjectSearchKey } from "./project-search-keys.ts";

/* while a chat is open */
export function useProjectSearchHotkey(onTrigger: (() => void) | null): void {
  const { bindings } = useShortcutBindings();

  useEffect(() => {
    if (onTrigger === null) {
      return;
    }

    const listener = (event: KeyboardEvent): void => {
      if (event.isComposing || !isProjectSearchKey(event, bindings)) {
        return;
      }

      event.preventDefault();
      onTrigger();
    };

    window.addEventListener("keydown", listener, { capture: true });
    return () => window.removeEventListener("keydown", listener, { capture: true });
  }, [onTrigger, bindings]);
}

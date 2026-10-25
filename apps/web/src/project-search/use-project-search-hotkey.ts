import { useEffect } from "react";

import { IS_MAC } from "../palette/use-palette-hotkey.ts";
import { isProjectSearchKey } from "./project-search-keys.ts";

export const PROJECT_SEARCH_KEYS = IS_MAC ? "⌘⇧F" : "Ctrl Shift F";

/* ⌘⇧F on Mac, Ctrl+Shift+F elsewhere, while a chat is open */
export function useProjectSearchHotkey(onTrigger: (() => void) | null): void {
  useEffect(() => {
    if (onTrigger === null) {
      return;
    }

    const listener = (event: KeyboardEvent): void => {
      if (event.isComposing || !isProjectSearchKey(event, IS_MAC)) {
        return;
      }

      event.preventDefault();
      onTrigger();
    };

    window.addEventListener("keydown", listener, { capture: true });
    return () => window.removeEventListener("keydown", listener, { capture: true });
  }, [onTrigger]);
}

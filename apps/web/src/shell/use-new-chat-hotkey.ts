import { useEffect } from "react";

import type { Bindings } from "../shortcuts/shortcut-actions.ts";
import { matchesAction, type MatchEvent } from "../shortcuts/shortcut-match.ts";
import { useShortcutBindings } from "../shortcuts/use-shortcut-bindings.ts";

export function isNewChatKey(event: MatchEvent, bindings: Bindings): boolean {
  return matchesAction(event, "chat.new", bindings);
}

/* browsers may keep ⌘N for a new window */
export function useNewChatHotkey(onTrigger: () => void): void {
  const { bindings } = useShortcutBindings();

  useEffect(() => {
    const listener = (event: KeyboardEvent): void => {
      if (isNewChatKey(event, bindings)) {
        event.preventDefault();
        onTrigger();
      }
    };

    window.addEventListener("keydown", listener);
    return () => window.removeEventListener("keydown", listener);
  }, [onTrigger, bindings]);
}

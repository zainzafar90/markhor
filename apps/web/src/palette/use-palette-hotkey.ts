import { useEffect } from "react";

import type { Bindings } from "../shortcuts/shortcut-actions.ts";
import { matchesAction, type MatchEvent } from "../shortcuts/shortcut-match.ts";
import { useShortcutBindings } from "../shortcuts/use-shortcut-bindings.ts";

export function isPaletteKey(event: MatchEvent, bindings: Bindings): boolean {
  return matchesAction(event, "palette.open", bindings);
}

export function usePaletteHotkey(onTrigger: () => void): void {
  const { bindings } = useShortcutBindings();

  useEffect(() => {
    const listener = (event: KeyboardEvent): void => {
      if (isPaletteKey(event, bindings)) {
        event.preventDefault();
        onTrigger();
      }
    };

    window.addEventListener("keydown", listener);
    return () => window.removeEventListener("keydown", listener);
  }, [onTrigger, bindings]);
}

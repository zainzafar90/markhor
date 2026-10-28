import { useCallback, useEffect, useMemo, useState } from "react";

import { shellEscape } from "./shell-focus.ts";
import type { DrawerScope } from "./use-shell-width.ts";

/* the list drawer; Escape or a new width class closes it */
export function useDrawer(scope: DrawerScope | null): {
  open: boolean;
  setOpen(open: boolean): void;
  close(): void;
} {
  const [state, setState] = useState({ open: false, scope });
  const open = state.open && state.scope === scope && scope !== null;
  const setOpen = useCallback((next: boolean) => setState({ open: next, scope }), [scope]);
  const close = useCallback(() => setState((current) => ({ ...current, open: false })), []);

  if (state.scope !== scope) {
    setState({ open: false, scope });
  }

  useEffect(() => {
    if (!open) {
      return;
    }

    const onKey = (event: KeyboardEvent): void => {
      if (shellEscape(event, document.querySelector("dialog[open]") !== null)) {
        event.preventDefault();
        close();
      }
    };

    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, close]);

  return useMemo(() => ({ open, setOpen, close }), [open, setOpen, close]);
}

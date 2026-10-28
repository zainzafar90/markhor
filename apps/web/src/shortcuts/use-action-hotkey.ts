import { useEffect } from "react";

import { useLatest } from "../ui/use-latest.ts";
import type { ActionId } from "./shortcut-actions.ts";
import { matchesAction } from "./shortcut-match.ts";
import { isRecordingTarget } from "./shortcut-record.ts";
import { actionInScope } from "./shortcut-scope.ts";
import { useShortcutBindings } from "./use-shortcut-bindings.ts";

export type ActionHotkeyOptions = {
  capture?: boolean;
  guard?: (event: KeyboardEvent) => boolean;
};

/* a null handler leaves the key alone */
export function useActionHotkey(
  id: ActionId,
  handler: (() => void) | null,
  options: ActionHotkeyOptions = {},
): void {
  const { bindings } = useShortcutBindings();
  const latest = useLatest(handler);
  const { capture = false, guard } = options;

  useEffect(() => {
    const listener = (event: KeyboardEvent): void => {
      if (
        latest.current === null ||
        event.defaultPrevented ||
        !actionInScope(id, event.target) ||
        isRecordingTarget(event.target) ||
        !matchesAction(event, id, bindings)
      ) {
        return;
      }

      if (guard !== undefined && !guard(event)) {
        return;
      }

      event.preventDefault();
      latest.current();
    };

    window.addEventListener("keydown", listener, { capture });

    return () => window.removeEventListener("keydown", listener, { capture });
  }, [id, bindings, capture, guard, latest]);
}

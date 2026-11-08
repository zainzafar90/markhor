import { useEffect, useState } from "react";

import { shellPart } from "../shell/shell-bridge.ts";

type FocusShortcutPart = { read(): Promise<string | null> };

export type GlobalRow = { label: string; shown: string };

export function globalRow(combo: string | null): GlobalRow | null {
  const shown = combo?.trim() ?? "";

  return shown === "" ? null : { label: "Focus Markhor (system-wide)", shown };
}

export function useGlobalRow(): GlobalRow | null {
  const [combo, setCombo] = useState<string | null>(null);

  useEffect(() => {
    const part = shellPart<FocusShortcutPart>("focusShortcut", ["read"]);

    if (part === null) {
      return;
    }

    part.read().then(setCombo, (error: unknown) => {
      console.warn("desktop shortcut unreadable", error);
    });
  }, []);

  return globalRow(combo);
}

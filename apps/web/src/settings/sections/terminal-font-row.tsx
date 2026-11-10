import { useSyncExternalStore, type ReactElement } from "react";

import { familyStore, saveFamily } from "../../terminal/terminal-font-family.ts";
import { FontFamilyRow } from "./typography/font-family-row.tsx";

export function TerminalFontRow(): ReactElement {
  const saved = useSyncExternalStore(familyStore.subscribe, familyStore.get);

  return (
    <FontFamilyRow
      title="Terminal font"
      note="An installed font, like a Nerd Font your prompt uses. Prompt symbols fall back to a bundled font."
      placeholder="JetBrainsMono Nerd Font Mono"
      fallback="IBM Plex Mono"
      saved={saved}
      save={saveFamily}
    />
  );
}

import type { ReactElement } from "react";

import { useShortcutHint } from "../shortcuts/use-shortcut-hint.ts";
import { Tooltip } from "../ui/tooltip.tsx";
import { insideTauri } from "./deck-host.ts";
import { DeckPlusIcon, DeckSearchIcon } from "./deck-icons.tsx";

const PALETTE_CAP = "⌘K";

export function DeckHeader(props: { onSearch(): void; onCreate(): void }): ReactElement {
  const palette = useShortcutHint("palette.open");
  const newChat = useShortcutHint("chat.new");

  return (
    <header className="deck-header">
      {insideTauri() && <span className="deck-traffic" aria-hidden="true" />}
      <Tooltip label="Search" keycap={palette?.cap}>
        <button
          type="button"
          className="deck-ghost"
          aria-label="Search"
          aria-haspopup="dialog"
          aria-keyshortcuts={palette?.aria}
          onClick={props.onSearch}
        >
          <DeckSearchIcon />
          <kbd className="kbd" aria-hidden="true">
            {palette?.cap ?? PALETTE_CAP}
          </kbd>
        </button>
      </Tooltip>
      <Tooltip label="New chat" keycap={newChat?.cap}>
        <button
          type="button"
          className="deck-ghost"
          aria-label="New chat"
          aria-keyshortcuts={newChat?.aria}
          onClick={props.onCreate}
        >
          <DeckPlusIcon />
        </button>
      </Tooltip>
    </header>
  );
}

import type { ReactElement } from "react";

import { PlusIcon, SearchIcon } from "../conversations/sidebar-rail.tsx";
import { useShortcutHint } from "../shortcuts/use-shortcut-hint.ts";
import { Tooltip } from "../ui/tooltip.tsx";

export function DeckHeader(props: { onSearch(): void; onCreate(): void }): ReactElement {
  const palette = useShortcutHint("palette.open");
  const newChat = useShortcutHint("chat.new");

  return (
    <header className="deck-header">
      <span className="brand">Zenro</span>
      <Tooltip label="Search" keycap={palette?.cap}>
        <button
          type="button"
          className="icon-button"
          aria-label="Search"
          aria-haspopup="dialog"
          aria-keyshortcuts={palette?.aria}
          onClick={props.onSearch}
        >
          <SearchIcon />
        </button>
      </Tooltip>
      <Tooltip label="New chat" keycap={newChat?.cap}>
        <button
          type="button"
          className="icon-button"
          aria-label="New chat"
          aria-keyshortcuts={newChat?.aria}
          onClick={props.onCreate}
        >
          <PlusIcon />
        </button>
      </Tooltip>
    </header>
  );
}

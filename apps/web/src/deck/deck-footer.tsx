import type { ReactElement } from "react";

import { ConnectionDot } from "../connection/connection-status.tsx";
import { SettingsIcon } from "../conversations/sidebar-rail.tsx";

export function DeckFooter(props: {
  shelfCount: number;
  onShelf(): void;
  onSettings(): void;
}): ReactElement {
  return (
    <footer className="deck-footer">
      <button type="button" className="deck-footer-shelf" onClick={props.onShelf}>
        Shelf <span className="tabular">{props.shelfCount}</span>
      </button>
      <ConnectionDot />
      <button
        type="button"
        className="icon-button"
        aria-label="Settings"
        title="Settings"
        onClick={props.onSettings}
      >
        <SettingsIcon />
      </button>
    </footer>
  );
}

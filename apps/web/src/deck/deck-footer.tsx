import type { ReactElement } from "react";

import { SettingsIcon } from "../conversations/sidebar-rail.tsx";
import { DeckEnvDots } from "./deck-env-dots.tsx";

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
      <DeckEnvDots />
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

import type { ReactElement, ReactNode } from "react";

import { SettingsIcon } from "../conversations/sidebar-rail.tsx";
import { DeckMachines } from "./deck-machines.tsx";

/* machines, then the caller's usage text, then settings */
export function DeckFooter(props: { onSettings(): void; children?: ReactNode }): ReactElement {
  return (
    <footer className="deck-footer">
      <DeckMachines />
      {props.children}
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

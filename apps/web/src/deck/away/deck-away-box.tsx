import type { ReactElement } from "react";

import { useMainView } from "../../shell/use-main-view.ts";
import { useShortcutHint } from "../../shortcuts/use-shortcut-hint.ts";
import { boxLine } from "./away-changes.ts";
import { awayLabel, sinceLabel } from "./away-clock.ts";
import { dismissAway, useAway } from "./away-store.ts";
import { catchUp } from "../state/use-deck-state.ts";
import "./deck-away.css";

/* above the cards while you have been away 30 minutes or more */
export function DeckAwayBox(props: {
  selected: string | null;
  onOpen(id: string): void;
}): ReactElement | null {
  const away = useAway();
  const [, showView] = useMainView();
  const hint = useShortcutHint("chat.next-up");

  if (away.kind === "none") {
    return null;
  }

  return (
    <section className="deck-away" aria-label="While you were away">
      <p className="deck-away-head">
        <strong>Away {awayLabel(away.since, away.endedAt)}</strong>
        <span className="deck-away-since tabular">since {sinceLabel(away.since)}</span>
      </p>
      <p className="deck-away-line">{boxLine(away.entries)}</p>
      <div className="deck-away-actions">
        <button
          type="button"
          className="deck-away-button"
          data-primary="true"
          aria-keyshortcuts={hint?.aria}
          onClick={() => catchUp(props.selected, props.onOpen)}
        >
          Catch up {hint !== null && <kbd>{hint.cap}</kbd>}
        </button>
        <button
          type="button"
          className="deck-away-button"
          onClick={() => showView({ kind: "away" })}
        >
          Summary
        </button>
        <button type="button" className="deck-away-dismiss" onClick={dismissAway}>
          Dismiss
        </button>
      </div>
    </section>
  );
}

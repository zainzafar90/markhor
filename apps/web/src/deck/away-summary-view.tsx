import { useEffect, type ReactElement } from "react";

import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import { useNow } from "../conversations/use-now.ts";
import { PaneHeader } from "../shell/pane-header.tsx";
import { useMainView } from "../shell/use-main-view.ts";
import { useShortcutHint } from "../shortcuts/use-shortcut-hint.ts";
import { summaryLine } from "./away-changes.ts";
import { awayLabel, sinceLabel } from "./away-clock.ts";
import { dismissAway, useAway } from "./away-store.ts";
import { AwaySummaryRow } from "./away-summary-row.tsx";
import { awayItems } from "./away-summary-model.ts";
import "./away-summary.css";

function useEscape(onEscape: () => void): void {
  useEffect(() => {
    const listener = (event: KeyboardEvent): void => {
      if (event.key === "Escape" && !event.defaultPrevented) {
        onEscape();
      }
    };

    window.addEventListener("keydown", listener);

    return () => window.removeEventListener("keydown", listener);
  }, [onEscape]);
}

/* "While you were away": one row per changed chat, acted on in place */
export function AwaySummaryView(props: {
  rows: readonly ChatRow[];
  onOpenDrawer: (() => void) | null;
  onOpen(id: string): void;
}): ReactElement {
  const away = useAway();
  const now = useNow();
  const [, showView] = useMainView();
  const hint = useShortcutHint("chat.next-up");
  const entries = away.kind === "away" ? away.entries : [];
  const items = awayItems(entries, props.rows);
  const first = items[0];

  function dismiss(): void {
    dismissAway();
    showView({ kind: "chat" });
  }

  useEscape(dismiss);

  return (
    <>
      <PaneHeader title="While you were away" onOpenDrawer={props.onOpenDrawer} />
      <div className="view-body away-view">
        {away.kind === "away" ? (
          <p className="away-view-sub">
            Away {awayLabel(away.since, away.endedAt)} since {sinceLabel(away.since)}.{" "}
            {summaryLine(entries)}.
          </p>
        ) : (
          <p className="view-note">Nothing changed while you were away.</p>
        )}
        <ul className="away-list">
          {items.map((item) => (
            <AwaySummaryRow
              key={item.entry.key}
              item={item}
              now={now}
              onOpen={() => props.onOpen(item.row.id)}
            />
          ))}
        </ul>
        <div className="away-view-foot">
          {first !== undefined && (
            <button
              type="button"
              className="away-view-start"
              onClick={() => props.onOpen(first.row.id)}
            >
              Start with {first.row.title} {hint !== null && <kbd>{hint.cap}</kbd>}
            </button>
          )}
          <button type="button" className="away-view-dismiss" onClick={dismiss}>
            Dismiss <kbd>esc</kbd>
          </button>
        </div>
      </div>
    </>
  );
}

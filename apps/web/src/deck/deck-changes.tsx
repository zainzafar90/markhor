import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { DiffTotals } from "../git/diff-summary.ts";
import { deckChangesQuery, latestTurnTotals } from "./deck-changes-queries.ts";

/* what a finished chat changed; null: unknown or nothing */
export function useDeckChanges(conversationId: string, enabled: boolean): DiffTotals | null {
  const session = useAppSession();
  const query = useQuery({
    ...deckChangesQuery(session, conversationId),
    enabled,
    select: latestTurnTotals,
  });

  return enabled ? (query.data ?? null) : null;
}

export function DeckChanges(props: { totals: DiffTotals }): ReactElement {
  return (
    <span className="deck-changes tabular">
      <span className="deck-added">+{props.totals.additions}</span>{" "}
      <span className="deck-removed">−{props.totals.deletions}</span>
    </span>
  );
}

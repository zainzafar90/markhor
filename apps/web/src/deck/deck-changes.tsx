import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { diffQuery } from "../git/use-diff.ts";
import { diffTotals, type DiffTotals } from "../git/diff-summary.ts";

const FRESH_MS = 30_000;

/* what a finished chat changed; null: unknown or nothing */
export function useDeckChanges(conversationId: string, enabled: boolean): DiffTotals | null {
  const session = useAppSession();
  const query = useQuery({ ...diffQuery(session, conversationId), enabled, staleTime: FRESH_MS });

  if (!enabled || query.data?.kind !== "ok") {
    return null;
  }

  const totals = diffTotals(query.data.diff.files);

  return totals.additions + totals.deletions === 0 ? null : totals;
}

export function DeckChanges(props: { totals: DiffTotals }): ReactElement {
  return (
    <span className="deck-changes tabular">
      <span className="deck-added">+{props.totals.additions}</span>{" "}
      <span className="deck-removed">−{props.totals.deletions}</span>
    </span>
  );
}

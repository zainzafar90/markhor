import { queryOptions } from "@tanstack/react-query";

import type { AppSession } from "../app/app-session.ts";
import type { TurnSummary } from "../contract/git/turn-diff-contract.ts";
import { turnDiffsKey } from "../environments/env-query-keys.ts";
import type { DiffTotals } from "../git/diff-summary.ts";
import { settled } from "../git/turn-load.ts";
import type { TurnListLoad } from "../git/use-turn-diffs.ts";

type ChangesSource = Pick<AppSession, "reportUnauthorized"> & {
  environment: Pick<AppSession["environment"], "key">;
  api: Pick<AppSession["api"], "getTurnDiffs">;
};

export function latestTurnTotals(load: TurnListLoad): DiffTotals | null {
  if (load.kind !== "ok") {
    return null;
  }

  let latest: TurnSummary | undefined;

  for (const turn of load.turns) {
    if (latest === undefined || turn.number > latest.number) {
      latest = turn;
    }
  }

  if (latest?.state !== "ready" || latest.added + latest.deleted === 0) {
    return null;
  }

  return { files: latest.files, additions: latest.added, deletions: latest.deleted };
}

export function deckChangesQuery(
  session: ChangesSource,
  conversationId: string,
): ReturnType<typeof queryOptions<TurnListLoad>> {
  return queryOptions({
    queryKey: turnDiffsKey(session.environment.key, conversationId),
    staleTime: (query) => (query.state.data?.kind === "failed" ? 0 : Infinity),
    queryFn: async (): Promise<TurnListLoad> => {
      const result = await session.api.getTurnDiffs(conversationId);

      return settled(session, result, (value) => ({ kind: "ok", turns: value.turns }));
    },
  });
}

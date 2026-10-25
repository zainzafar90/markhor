import { useQuery } from "@tanstack/react-query";

import type { ApiResult } from "../api/zenro-api.ts";
import type { AppSession } from "../app/app-session.ts";
import { useAppSession } from "../app/app-context.tsx";
import type {
  TurnDiffReply,
  TurnList,
  TurnSummary,
  TurnUntil,
} from "../contract/turn-diff-contract.ts";
import { turnDiffKey, turnDiffsKey } from "../environments/env-query-keys.ts";
import { untilKey } from "./diff-scope.ts";

/* rows change on checkpoint events, which invalidate this key */
const ROWS_STALE_MS = 60_000;

type Failed<T> = { kind: "failed"; result: Exclude<ApiResult<T>, { kind: "ok" }> };

/* a typed refusal stays data, not a thrown error */
export type TurnListLoad = { kind: "ok"; turns: TurnSummary[] } | Failed<TurnList>;
export type TurnDiffLoad = { kind: "ok"; diff: TurnDiffReply } | Failed<TurnDiffReply>;

function refused<T>(session: AppSession, result: Exclude<ApiResult<T>, { kind: "ok" }>): Failed<T> {
  if (result.kind === "rejected" && result.status === 401) {
    session.reportUnauthorized();
  }

  return { kind: "failed", result };
}

export function turnListQuery(session: AppSession, conversationId: string) {
  return {
    queryKey: turnDiffsKey(session.environment.key, conversationId),
    staleTime: ROWS_STALE_MS,
    queryFn: async (): Promise<TurnListLoad> => {
      const result = await session.api.getTurnDiffs(conversationId);

      return result.kind === "ok"
        ? { kind: "ok", turns: result.value.turns }
        : refused(session, result);
    },
  };
}

export function turnDiffQuery(
  session: AppSession,
  conversationId: string,
  runId: string,
  until: TurnUntil,
) {
  return {
    queryKey: turnDiffKey(session.environment.key, conversationId, runId, untilKey(until)),
    queryFn: async (): Promise<TurnDiffLoad> => {
      const result = await session.api.getTurnDiff(conversationId, runId, until);

      return result.kind === "ok" ? { kind: "ok", diff: result.value } : refused(session, result);
    },
  };
}

/* one shared read; each row picks its own turn */
export function useTurnSummary(conversationId: string, runId: string | null): TurnSummary | null {
  const session = useAppSession();
  const query = useQuery({
    ...turnListQuery(session, conversationId),
    select: (load) =>
      load.kind === "ok" ? (load.turns.find((turn) => turn.run_id === runId) ?? null) : null,
  });

  return runId === null ? null : (query.data ?? null);
}

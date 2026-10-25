import { useQuery } from "@tanstack/react-query";
import { useState } from "react";

import { apiValue } from "../api/api-value.ts";
import { describeFailure } from "../api/zenro-api.ts";
import { useAppSession, useSyncSnapshot } from "../app/app-context.tsx";
import type { RewindState } from "../contract/rewind-reply-contract.ts";
import { rewindStateKey } from "../environments/env-query-keys.ts";

/* the newest rewind that can still be undone; events refresh it */
export function useRewindState(conversationId: string): RewindState | null {
  const session = useAppSession();
  const query = useQuery({
    queryKey: rewindStateKey(session.environment.key, conversationId),
    queryFn: () => apiValue(session, session.api.getRewindState(conversationId)),
    staleTime: Infinity,
    retry: false,
  });

  return query.data?.rewind ?? null;
}

export type UndoAction =
  | { kind: "idle" }
  | { kind: "working" }
  | { kind: "failed"; message: string };

/* the turns come back through the rewind_undone event */
export function useUndoRewind(conversationId: string): {
  action: UndoAction;
  blocked: string | null;
  undo(rewindId: string): void;
} {
  const session = useAppSession();
  const { connection } = useSyncSnapshot();
  const [action, setAction] = useState<UndoAction>({ kind: "idle" });

  async function undo(rewindId: string): Promise<void> {
    setAction({ kind: "working" });

    const result = await session.api.undoRewind(conversationId, rewindId);

    setAction(
      result.kind === "ok"
        ? { kind: "idle" }
        : { kind: "failed", message: describeFailure(result) },
    );
  }

  return {
    action,
    blocked: connection === "connected" ? null : "Not connected",
    undo: (rewindId) => void undo(rewindId),
  };
}

import { useQuery } from "@tanstack/react-query";
import { useState } from "react";

import { apiValue } from "../api/api-value.ts";
import { describeFailure } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import { useOfflineReason } from "../connection/use-offline-reason.ts";
import type { RewindState } from "../contract/transfer/rewind-reply-contract.ts";
import { rewindStateKey } from "../environments/env-query-keys.ts";
import type { ChatActionState } from "./chat-action-state.ts";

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

/* the turns come back through the rewind_undone event */
export function useUndoRewind(conversationId: string): {
  action: ChatActionState;
  blocked: string | null;
  undo(rewindId: string): void;
} {
  const session = useAppSession();
  const blocked = useOfflineReason();
  const [action, setAction] = useState<ChatActionState>({ kind: "idle" });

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
    blocked,
    undo: (rewindId) => void undo(rewindId),
  };
}

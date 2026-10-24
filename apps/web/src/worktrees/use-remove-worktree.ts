import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useState } from "react";

import type { AppSession } from "../app/app-session.ts";
import { staleKeys } from "../environments/env-invalidation.ts";
import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";
import { keptBecause } from "./worktree-labels.ts";

export type RemoveState =
  | { kind: "removing" }
  | { kind: "removed" }
  | { kind: "kept"; message: string }
  | { kind: "failed"; message: string };

/* the server checks; nothing with work is deleted */
export function useRemoveWorktree(session: AppSession): {
  states: ReadonlyMap<string, RemoveState>;
  remove(worktreeId: string): void;
} {
  const queryClient = useQueryClient();
  const [states, setStates] = useState<ReadonlyMap<string, RemoveState>>(new Map());

  const remove = useCallback(
    (worktreeId: string) => {
      const set = (state: RemoveState): void =>
        setStates((current) => new Map(current).set(worktreeId, state));

      set({ kind: "removing" });
      void session.api.removeWorktree(worktreeId).then((result) => {
        if (result.kind !== "ok") {
          set({
            kind: "failed",
            message: workspaceErrorCopy(result, { envLabel: session.environment.label }),
          });
          return;
        }

        set(
          result.value.outcome === "removed"
            ? { kind: "removed" }
            : { kind: "kept", message: keptBecause(result.value.reasons) },
        );
        staleKeys(session.environment.key, null).forEach(
          (queryKey) => void queryClient.invalidateQueries({ queryKey }),
        );
      });
    },
    [queryClient, session],
  );

  return { states, remove };
}

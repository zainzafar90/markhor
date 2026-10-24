import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useState } from "react";

import type { PublishReply } from "../contract/git-contract.ts";
import type { AppSession } from "../app/app-session.ts";
import { staleKeys } from "../environments/env-invalidation.ts";
import { workspaceErrorCopy, type CopyContext } from "../errors/workspace-error-copy.ts";

export type PublishState =
  | { kind: "idle" }
  | { kind: "publishing" }
  | { kind: "failed"; message: string; unknown: boolean }
  | { kind: "published"; reply: PublishReply };

/* publish converges, so a retry is always safe */
export function usePublish(
  session: AppSession,
  conversationId: string,
  context: CopyContext,
): { state: PublishState; publish(message: string | null): void; reset(): void } {
  const queryClient = useQueryClient();
  const [state, setState] = useState<PublishState>({ kind: "idle" });
  const { envLabel, baseBranch } = context;

  const publish = useCallback(
    (message: string | null) => {
      setState({ kind: "publishing" });
      void session.api.publish(conversationId, { message }).then((result) => {
        staleKeys(session.environment.key, null).forEach(
          (queryKey) => void queryClient.invalidateQueries({ queryKey }),
        );

        if (result.kind === "ok") {
          setState({ kind: "published", reply: result.value });
          return;
        }

        if (result.kind === "rejected" && result.status === 401) {
          session.reportUnauthorized();
        }

        setState({
          kind: "failed",
          message:
            result.kind === "unknown"
              ? `No reply from ${envLabel} (${result.reason}). Publishing again is safe; it picks up where it stopped.`
              : workspaceErrorCopy(result, { envLabel, baseBranch }),
          unknown: result.kind === "unknown" || result.error.error === "git_timeout",
        });
      });
    },
    [baseBranch, conversationId, envLabel, queryClient, session],
  );

  return { state, publish, reset: () => setState({ kind: "idle" }) };
}

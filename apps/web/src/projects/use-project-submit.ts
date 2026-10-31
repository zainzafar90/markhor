import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useRef, useState } from "react";

import type { ProjectReply } from "../contract/workspace/project-contract.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import type { AppSession } from "../app/app-session.ts";
import { staleKeys } from "../environments/env-invalidation.ts";
import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";

export type SubmitState = { kind: "idle" } | { kind: "busy" } | { kind: "failed"; message: string };

/* same id after a lost reply; a fresh one after a refusal */
export function useProjectSubmit(
  session: AppSession,
  onDone: () => void,
): {
  state: SubmitState;
  submit(send: (projectId: string) => Promise<ApiResult<ProjectReply>>): void;
} {
  const queryClient = useQueryClient();
  const projectId = useRef(uuidV7());
  const [state, setState] = useState<SubmitState>({ kind: "idle" });

  const submit = useCallback(
    (send: (projectId: string) => Promise<ApiResult<ProjectReply>>) => {
      setState({ kind: "busy" });
      void send(projectId.current).then((result) => {
        if (result.kind === "ok") {
          staleKeys(session.environment.key, null).forEach(
            (queryKey) => void queryClient.invalidateQueries({ queryKey }),
          );
          onDone();
          return;
        }

        if (result.kind === "rejected") {
          projectId.current = uuidV7();
        }

        setState({
          kind: "failed",
          message: workspaceErrorCopy(result, { envLabel: session.environment.label }),
        });
      });
    },
    [onDone, queryClient, session],
  );

  return { state, submit };
}

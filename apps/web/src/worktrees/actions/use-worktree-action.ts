import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useState } from "react";

import type { MarkhorApi } from "../../api/markhor-api.ts";
import type { ApiResult } from "../../api/api-result.ts";
import type { AppSession } from "../../app/app-session.ts";
import { refreshWorktreeAction, type ActionRefresh } from "./worktree-action-refresh.ts";
import { refusalText } from "./worktree-refusal-text.ts";

export type ActionState<T> =
  | { kind: "idle" }
  | { kind: "busy" }
  | { kind: "failed"; message: string }
  | { kind: "done"; value: T };

/* one server call; affected cached reads refresh after */
export function useWorktreeAction<A extends unknown[], T>(
  session: AppSession,
  call: (api: MarkhorApi, ...args: A) => Promise<ApiResult<T>>,
  onDone?: (value: T) => void,
  /* false for reads like a dry run */
  refresh: false | ActionRefresh | ((value: T) => ActionRefresh) = false,
): { state: ActionState<T>; run(...args: A): void; reset(): void } {
  const queryClient = useQueryClient();
  const [state, setState] = useState<ActionState<T>>({ kind: "idle" });

  const run = useCallback(
    (...args: A) => {
      setState({ kind: "busy" });
      void call(session.api, ...args).then((result) => {
        if (result.kind !== "ok") {
          setState({ kind: "failed", message: refusalText(result, session.environment.label) });
          return;
        }

        setState({ kind: "done", value: result.value });

        if (refresh) {
          void refreshWorktreeAction(
            queryClient,
            session.environment.key,
            typeof refresh === "function" ? refresh(result.value) : refresh,
          );
        }

        onDone?.(result.value);
      });
    },
    [call, onDone, queryClient, refresh, session],
  );

  const reset = useCallback(() => setState({ kind: "idle" }), []);

  return { state, run, reset };
}

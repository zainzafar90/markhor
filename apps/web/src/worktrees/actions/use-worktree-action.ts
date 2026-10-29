import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useState } from "react";

import type { ApiResult, ZenroApi } from "../../api/zenro-api.ts";
import type { AppSession } from "../../app/app-session.ts";
import { envRootKey } from "../../environments/env-query-keys.ts";
import { refusalText } from "./worktree-refusal-text.ts";

export type ActionState<T> =
  | { kind: "idle" }
  | { kind: "busy" }
  | { kind: "failed"; message: string }
  | { kind: "done"; value: T };

/* one server call; every cached read of the server refreshes after */
export function useWorktreeAction<A extends unknown[], T>(
  session: AppSession,
  call: (api: ZenroApi, ...args: A) => Promise<ApiResult<T>>,
  onDone?: (value: T) => void,
  /* false for reads like a dry run */
  refresh = true,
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
          void queryClient.invalidateQueries({ queryKey: envRootKey(session.environment.key) });
        }

        onDone?.(result.value);
      });
    },
    [call, onDone, queryClient, refresh, session],
  );

  const reset = useCallback(() => setState({ kind: "idle" }), []);

  return { state, run, reset };
}

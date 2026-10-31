import { useQueryClient, type QueryClient } from "@tanstack/react-query";
import { useSyncExternalStore } from "react";

import { uuidV7 } from "../api/uuid-v7.ts";
import { failureMessage } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { AppSession } from "../app/app-session.ts";
import type { ScriptRun, ScriptRunReply } from "../contract/workspace/project-script-contract.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import { launchError, setLaunchError, subscribeLaunchErrors } from "./script-launch-errors.ts";
import { scriptRunsKey, withRun } from "./script-queries.ts";

async function settle(
  session: AppSession,
  client: QueryClient,
  conversationId: string,
  result: ApiResult<ScriptRunReply>,
): Promise<void> {
  const key = scriptRunsKey(session.environment.key, conversationId);

  if (result.kind !== "ok") {
    setLaunchError(conversationId, failureMessage(result, session.reportUnauthorized));
    await client.invalidateQueries({ queryKey: key, exact: true });
    return;
  }

  setLaunchError(conversationId, null);
  client.setQueryData<ScriptRun[]>(key, (runs) => withRun(runs, result.value.run));
}

/* one run id per click; a retry would reuse it */
export function useOwnedScriptLauncher(): (
  session: AppSession,
  conversationId: string,
  name: string,
) => void {
  const client = useQueryClient();

  return (session, conversationId, name) => {
    const body = { run_id: uuidV7(), name };

    void session.api
      .startScriptRun(conversationId, body)
      .then((result) => settle(session, client, conversationId, result));
  };
}

export function useScriptLauncher(): (conversationId: string, name: string) => void {
  const session = useAppSession();
  const launch = useOwnedScriptLauncher();

  return (conversationId, name) => launch(session, conversationId, name);
}

export function useScriptStopper(): (conversationId: string, runId: string) => void {
  const session = useAppSession();
  const client = useQueryClient();

  return (conversationId, runId) => {
    void session.api
      .stopScriptRun(runId)
      .then((result) => settle(session, client, conversationId, result));
  };
}

export function useLaunchError(conversationId: string): string | null {
  return useSyncExternalStore(subscribeLaunchErrors, () => launchError(conversationId));
}

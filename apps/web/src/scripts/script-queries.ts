import { failureMessage, type ApiResult } from "../api/zenro-api.ts";
import type { AppSession } from "../app/app-session.ts";
import type { ProjectScript, ScriptRun } from "../contract/project-script-contract.ts";
import { envRootKey } from "../environments/env-query-keys.ts";

/* runs poll only while one is live */
export const RUN_POLL_MS = 1_000;

export function scriptsKey(envKey: string, projectId: string): readonly unknown[] {
  return [...envRootKey(envKey), "scripts", projectId];
}

export function scriptRunsKey(envKey: string, conversationId: string): readonly unknown[] {
  return [...envRootKey(envKey), "script-runs", conversationId];
}

function valueOf<T>(session: AppSession, result: ApiResult<T>): T {
  if (result.kind !== "ok") {
    throw new Error(failureMessage(result, session.reportUnauthorized));
  }

  return result.value;
}

export function projectScriptsQuery(session: AppSession, projectId: string | null) {
  return {
    queryKey: scriptsKey(session.environment.key, projectId ?? "none"),
    queryFn: async (): Promise<ProjectScript[]> => {
      if (projectId === null) {
        return [];
      }

      return valueOf(session, await session.api.getProjectScripts(projectId)).scripts;
    },
    staleTime: 30_000,
  };
}

export function anyRunning(runs: readonly ScriptRun[] | undefined): boolean {
  return runs?.some((run) => run.status === "running") ?? false;
}

export function scriptRunsQuery(session: AppSession, conversationId: string) {
  return {
    queryKey: scriptRunsKey(session.environment.key, conversationId),
    queryFn: async (): Promise<ScriptRun[]> =>
      valueOf(session, await session.api.listScriptRuns(conversationId)).runs,
    refetchInterval: (query: { state: { data?: ScriptRun[] } }) =>
      anyRunning(query.state.data) ? RUN_POLL_MS : false,
  };
}

/* the newest run per name replaces its older one */
export function withRun(runs: readonly ScriptRun[] | undefined, run: ScriptRun): ScriptRun[] {
  return [...(runs ?? []).filter((each) => each.name !== run.name), run];
}

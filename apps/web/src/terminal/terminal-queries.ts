import { failureMessage, type ApiResult } from "../api/zenro-api.ts";
import type { AppSession } from "../app/app-session.ts";
import type { TerminalAccess, TerminalInfo } from "../contract/terminal-contract.ts";
import { envRootKey } from "../environments/env-query-keys.ts";

export function terminalAccessKey(envKey: string): readonly unknown[] {
  return [...envRootKey(envKey), "terminal-access"];
}

export function terminalListKey(envKey: string, conversationId: string): readonly unknown[] {
  return [...envRootKey(envKey), "terminals", conversationId];
}

function valueOf<T>(session: AppSession, result: ApiResult<T>): T {
  if (result.kind !== "ok") {
    throw new Error(failureMessage(result, session.reportUnauthorized));
  }

  return result.value;
}

/* read when the pane opens and after a change, never polled */
export function terminalAccessQuery(session: AppSession) {
  return {
    queryKey: terminalAccessKey(session.environment.key),
    queryFn: async (): Promise<TerminalAccess> =>
      valueOf(session, await session.api.getTerminalAccess()),
    staleTime: 0,
  };
}

export function terminalListQuery(session: AppSession, conversationId: string) {
  return {
    queryKey: terminalListKey(session.environment.key, conversationId),
    queryFn: async (): Promise<TerminalInfo[]> =>
      valueOf(session, await session.api.listTerminals(conversationId)).terminals,
    staleTime: 0,
  };
}

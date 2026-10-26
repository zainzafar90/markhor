import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import type { TerminalAccess, TerminalInfo } from "../contract/terminal-contract.ts";
import { chatKey, envRootKey } from "../environments/env-query-keys.ts";

export function terminalAccessKey(envKey: string): readonly unknown[] {
  return [...envRootKey(envKey), "terminal-access"];
}

export const terminalListKey = chatKey("terminals");

/* read when the pane opens and after a change, never polled */
export function terminalAccessQuery(session: AppSession) {
  return {
    queryKey: terminalAccessKey(session.environment.key),
    queryFn: (): Promise<TerminalAccess> => apiValue(session, session.api.getTerminalAccess()),
    staleTime: 0,
  };
}

export function terminalListQuery(session: AppSession, conversationId: string) {
  return {
    queryKey: terminalListKey(session.environment.key, conversationId),
    queryFn: async (): Promise<TerminalInfo[]> =>
      (await apiValue(session, session.api.listTerminals(conversationId))).terminals,
    staleTime: 0,
  };
}

import { useQueryClient } from "@tanstack/react-query";
import { useRef } from "react";

import type { AppSession } from "../app/app-session.ts";
import {
  useAgentTerminal,
  type AgentTerminal,
  type TerminalLine,
} from "../agents/use-agent-terminal.ts";
import { watchAccountLogin } from "./accounts-login-refresh.ts";
import { refreshAccounts } from "./accounts-queries.ts";

export function useAccountLoginTerminal(
  session: AppSession,
  line: TerminalLine | null,
  onShowTerminal: (chatId: string) => void,
): AgentTerminal {
  const client = useQueryClient();
  const login = useRef<string | null>(null);
  const api = {
    ...session.api,
    async openTerminal(...args: Parameters<typeof session.api.openTerminal>) {
      const opened = await session.api.openTerminal(...args);

      if (opened.kind === "ok") {
        login.current = opened.value.terminal.terminal_id;
      }

      return opened;
    },
  };

  return useAgentTerminal({ ...session, api }, line, true, (chatId) => {
    const loginId = login.current;

    if (loginId !== null) {
      watchAccountLogin(
        client,
        session.environment.key,
        chatId,
        loginId,
        () => {
          void refreshAccounts(session, client).catch((error: unknown) => {
            console.warn("markhor: could not refresh accounts after sign in", error);
          });
        },
        { ...session.api, reportUnauthorized: session.reportUnauthorized },
      );
    }

    onShowTerminal(chatId);
  });
}

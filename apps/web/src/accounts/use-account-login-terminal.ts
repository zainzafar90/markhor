import { useQueryClient } from "@tanstack/react-query";
import { useRef } from "react";

import type { AppSession } from "../app/app-session.ts";
import {
  SIGN_IN_CHAT,
  useLoginTerminal,
  type LoginTerminal,
} from "../agents/use-login-terminal.ts";
import { watchAccountLogin } from "./accounts-login-refresh.ts";
import { refreshAccounts } from "./accounts-queries.ts";

export function useAccountLoginTerminal(
  session: AppSession,
  command: string | null,
): LoginTerminal {
  const client = useQueryClient();
  const stopWatching = useRef<(() => void) | null>(null);
  const login = useLoginTerminal(session, command, (terminalId) => {
    stopWatching.current?.();
    stopWatching.current = watchAccountLogin(
      client,
      session.environment.key,
      SIGN_IN_CHAT,
      terminalId,
      () => {
        void refreshAccounts(session, client).catch((error: unknown) => {
          console.warn("markhor: could not refresh accounts after sign in", error);
        });
      },
      { ...session.api, reportUnauthorized: session.reportUnauthorized },
    );
  });

  return {
    ...login,
    close() {
      stopWatching.current?.();
      stopWatching.current = null;
      login.close();
    },
  };
}

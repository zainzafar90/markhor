import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef } from "react";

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

  function refresh(): void {
    void refreshAccounts(session, client).catch((error: unknown) => {
      console.warn("markhor: could not refresh accounts after sign in", error);
    });
  }

  function stop(): void {
    stopWatching.current?.();
    stopWatching.current = null;
  }

  useEffect(() => () => stopWatching.current?.(), []);

  return useLoginTerminal(session, command, {
    onOpened(terminalId) {
      stop();
      stopWatching.current = watchAccountLogin(
        client,
        session.environment.key,
        SIGN_IN_CHAT,
        terminalId,
        refresh,
        { ...session.api, reportUnauthorized: session.reportUnauthorized },
      );
    },
    /* close ends the watcher; refresh here */
    onClosed() {
      stop();
      refresh();
    },
  });
}

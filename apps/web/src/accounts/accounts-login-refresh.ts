import type { QueryClient } from "@tanstack/react-query";

import type { TerminalInfo } from "../contract/workspace/terminal-contract.ts";
import type { TerminalApi } from "../terminal/terminal-api.ts";
import { terminalListKey } from "../terminal/terminal-queries.ts";

export function watchAccountLogin(
  client: QueryClient,
  envKey: string,
  chatId: string,
  login: string,
  refresh: () => void,
  connection: Pick<TerminalApi, "streamTerminal"> & { reportUnauthorized(): void },
): () => void {
  const key = terminalListKey(envKey, chatId);
  const matches = JSON.stringify(key);
  let closed = false;
  let stopStream: (() => void) | null = null;

  function stop(): void {
    if (closed) {
      return;
    }

    closed = true;
    unsubscribe();
    stopStream?.();
  }

  function complete(): void {
    if (closed) {
      return;
    }

    stop();
    refresh();
  }

  const unsubscribe = client.getQueryCache().subscribe((event) => {
    if (JSON.stringify(event.query.queryKey) !== matches) {
      return;
    }

    if (event.type === "removed") {
      stop();
      return;
    }

    if (event.type !== "updated" || event.action.type !== "success") {
      return;
    }

    const list = client.getQueryData<TerminalInfo[]>(key);

    if (list === undefined) {
      return;
    }

    const terminal = list.find((each) => each.terminal_id === login);

    if (terminal === undefined || terminal.ended !== null) {
      complete();
    }
  });

  stopStream = connection.streamTerminal(login, {
    onWrite() {},
    onReset() {},
    onState() {},
    onEnded: complete,
    onGone: complete,
    onOff: stop,
    onUnauthorized: () => {
      stop();
      connection.reportUnauthorized();
    },
    onFailed: (message) => {
      stop();
      console.warn("markhor: could not watch account login terminal", message);
    },
  });

  if (closed) {
    stopStream();
  }

  return stop;
}

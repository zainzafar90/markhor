import { useEffect, useRef, useState } from "react";

import type { AppSession } from "../app/app-session.ts";
import { createLoginShell, type LoginShell } from "./sign-in/login-shell.ts";

/* the server's nil sign-in chat id */
export const SIGN_IN_CHAT = "00000000-0000-0000-0000-000000000000";

export type LoginTerminal = {
  /* the server that opened the terminal */
  session: AppSession;
  terminalId: string | null;
  busy: boolean;
  problem: string | null;
  run(): void;
  close(): void;
  fail(message: string): void;
};

type LoginHooks = {
  /* gets the new terminal id */
  onOpened?(terminalId: string): void;
  /* after the shell closed cleanly */
  onClosed?(): void;
};

/* shell follows the connection, not the session wrapper */
export function useLoginTerminal(
  session: AppSession,
  command: string | null,
  hooks: LoginHooks = {},
): LoginTerminal {
  const [terminalId, setTerminalId] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const shellRef = useRef<LoginShell | null>(null);

  const { api } = session;
  const [owner, setOwner] = useState(api);

  if (owner !== api) {
    setOwner(api);
    setTerminalId(null);
    setBusy(false);
    setProblem(null);
  }

  useEffect(() => {
    const shell = createLoginShell(api);

    shellRef.current = shell;

    return () => {
      shellRef.current = null;
      shell.dispose();
    };
  }, [api]);

  async function run(): Promise<void> {
    const shell = shellRef.current;

    if (command === null || shell === null) {
      return;
    }

    setBusy(true);
    setProblem(null);

    const started = await shell.start(command);

    if (started.kind === "abandoned") {
      return;
    }

    setBusy(false);

    if (started.kind === "failed") {
      setProblem(started.problem);
    } else if (started.kind === "opened") {
      setProblem(started.refused);
      setTerminalId(started.id);
      hooks.onOpened?.(started.id);
    }
  }

  async function close(): Promise<void> {
    setTerminalId(null);

    const failed = await shellRef.current?.close();

    if (failed) {
      setProblem(failed);
      return;
    }

    hooks.onClosed?.();
  }

  return {
    session,
    terminalId,
    busy,
    problem,
    run: () => void run(),
    close: () => void close(),
    fail: (message) => {
      shellRef.current?.forget();
      setTerminalId(null);
      setProblem(message);
    },
  };
}

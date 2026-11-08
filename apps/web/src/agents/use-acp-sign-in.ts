import { useState } from "react";

import { describeServerFailure } from "../api/markhor-api.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import type { AppSession } from "../app/app-session.ts";

const FIRST_SIZE = { cols: 80, rows: 24 };

export type AcpSignIn = {
  terminalId: string | null;
  busy: boolean;
  problem: string | null;
  start(): void;
  finish(): void;
  fail(message: string): void;
};

export function useAcpSignIn(session: AppSession, agentId: string): AcpSignIn {
  const [terminalId, setTerminalId] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);

  async function start(): Promise<void> {
    setBusy(true);
    setProblem(null);

    const opened = await session.api.openSignInTerminal(agentId, {
      terminal_id: uuidV7(),
      ...FIRST_SIZE,
    });

    setBusy(false);

    if (opened.kind !== "ok") {
      setProblem(describeServerFailure(opened));
      return;
    }

    setTerminalId(opened.value.terminal.terminal_id);
  }

  async function finish(): Promise<void> {
    const open = terminalId;

    setTerminalId(null);

    if (open === null) {
      return;
    }

    const closed = await session.api.closeTerminal(open);

    if (closed.kind !== "ok") {
      setProblem(describeServerFailure(closed));
    }
  }

  return {
    terminalId,
    busy,
    problem,
    start: () => void start(),
    finish: () => void finish(),
    fail: (message) => {
      setTerminalId(null);
      setProblem(message);
    },
  };
}

import { useState } from "react";

import { describeServerFailure } from "../api/markhor-api.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import type { AppSession } from "../app/app-session.ts";
import { createInputPump } from "../terminal/terminal-input-pump.ts";

/* the server's nil sign-in chat id */
export const SIGN_IN_CHAT = "00000000-0000-0000-0000-000000000000";
const FIRST_SIZE = { cols: 80, rows: 24 };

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

/* onOpened gets the new terminal id */
export function useLoginTerminal(
  session: AppSession,
  command: string | null,
  onOpened?: (terminalId: string) => void,
): LoginTerminal {
  const [terminalId, setTerminalId] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);

  async function run(): Promise<void> {
    if (command === null) {
      return;
    }

    setBusy(true);
    setProblem(null);

    const opened = await session.api.openLoginTerminal({ terminal_id: uuidV7(), ...FIRST_SIZE });

    if (opened.kind !== "ok") {
      setBusy(false);
      setProblem(describeServerFailure(opened));
      return;
    }

    const id = opened.value.terminal.terminal_id;
    let refused: string | null = null;
    const pump = createInputPump({
      send: (body) => session.api.sendTerminalInput(id, body),
      onRefused: (message) => {
        refused = message;
      },
    });

    pump.write(new TextEncoder().encode(`${command}\r`));
    await pump.idle();
    pump.dispose();
    setBusy(false);
    setProblem(refused);
    setTerminalId(id);
    onOpened?.(id);
  }

  async function close(): Promise<void> {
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
    session,
    terminalId,
    busy,
    problem,
    run: () => void run(),
    close: () => void close(),
    fail: (message) => {
      setTerminalId(null);
      setProblem(message);
    },
  };
}

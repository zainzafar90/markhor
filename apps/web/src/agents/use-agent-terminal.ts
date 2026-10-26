import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import { uuidV7 } from "../api/uuid-v7.ts";
import { describeFailure } from "../api/zenro-api.ts";
import type { AppSession } from "../app/app-session.ts";
import { createInputPump } from "../terminal/terminal-input-pump.ts";
import { terminalListKey } from "../terminal/terminal-queries.ts";
import type { LinePlan } from "./agent-card-model.ts";

const FIRST_SIZE = { cols: 80, rows: 24 };

export type TerminalLine = Extract<LinePlan, { kind: "terminal" }>;

export type AgentTerminal = {
  busy: boolean;
  problem: string | null;
  run(): void;
};

/* types a fixed command into a new terminal tab; enter runs it, else it waits on the prompt */
export function useAgentTerminal(
  session: AppSession,
  line: TerminalLine | null,
  enter: boolean,
  onShowTerminal: (chatId: string) => void,
): AgentTerminal {
  const client = useQueryClient();
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);

  async function run(): Promise<void> {
    if (line === null) {
      return;
    }

    setBusy(true);
    setProblem(null);

    const opened = await session.api.openTerminal(line.chatId, {
      terminal_id: uuidV7(),
      ...FIRST_SIZE,
    });

    if (opened.kind !== "ok") {
      setBusy(false);
      setProblem(opened.kind === "rejected" ? opened.error.message : describeFailure(opened));
      return;
    }

    const terminalId = opened.value.terminal.terminal_id;
    let refused: string | null = null;
    const pump = createInputPump({
      send: (body) => session.api.sendTerminalInput(terminalId, body),
      onRefused: (message) => {
        refused = message;
      },
    });

    pump.write(new TextEncoder().encode(enter ? `${line.command}\r` : line.command));
    await pump.idle();
    pump.dispose();
    await client.invalidateQueries({
      queryKey: terminalListKey(session.environment.key, line.chatId),
      exact: true,
    });
    setBusy(false);
    setProblem(refused);
    onShowTerminal(line.chatId);
  }

  return { busy, problem, run: () => void run() };
}

import type { CommandStatus } from "../../contract/run/command-contract.ts";

export type WaitingKind = "none" | "queued" | "waiting";

/* sending: the server has not accepted it yet */
export type WaitingCommand = "sending" | CommandStatus;

export type WaitingRun = "pending" | "started" | "ended";

export function waitingKind(
  command: WaitingCommand,
  run: WaitingRun,
  hasOutput: boolean,
): WaitingKind {
  if (hasOutput || run === "ended") {
    return "none";
  }

  switch (command) {
    case "sending": {
      return "queued";
    }
    case "dispatching":
    case "running": {
      return "waiting";
    }
    default: {
      /* queued rows and chips already say it */
      return "none";
    }
  }
}

import type { CommandStatus } from "../../contract/run/command-contract.ts";

/* queued: before the run; working: the status line */
export type WaitingKind = "none" | "queued" | "working";

/* sending: the server has not accepted it yet */
export type WaitingCommand = "sending" | CommandStatus;

export type WaitingRun = "pending" | "started" | "ended";

export function waitingKind(command: WaitingCommand, run: WaitingRun): WaitingKind {
  if (run === "ended") {
    return "none";
  }

  switch (command) {
    case "sending": {
      return "queued";
    }
    case "dispatching":
    case "running": {
      return "working";
    }
    default: {
      /* queued rows and chips already say it */
      return "none";
    }
  }
}

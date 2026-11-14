import type { CommandStatus } from "../../contract/run/command-contract.ts";

/* queued shows Queued; working shows word */
export type WaitingKind = "none" | "queued" | "working";

/* sending: the server has not accepted it yet */
export type WaitingCommand = "sending" | CommandStatus;

/* ended: the last run ended before output */
export type WaitingRun = "pending" | "started" | "ended";

export function waitingKind(command: WaitingCommand, run: WaitingRun): WaitingKind {
  switch (command) {
    case "sending":
    case "queued": {
      return "queued";
    }
    case "dispatching":
    case "running":
    case "steering": {
      return run === "ended" ? "none" : "working";
    }
    default: {
      return "none";
    }
  }
}

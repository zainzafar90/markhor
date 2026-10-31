import type { TransferView } from "../contract/transfer/transfer-contract.ts";

export type ProgressAction = "open" | "try-again" | "cancel";

export type ProgressView = {
  text: string;
  tone: "busy" | "done" | "failed" | "waiting";
  action: ProgressAction | null;
};

/* the source is locked from "locked" until the move settles */
export function progressView(view: TransferView, targetName: string): ProgressView {
  switch (view.state) {
    case "preflight": {
      return { text: "Checking…", tone: "busy", action: null };
    }
    case "locked": {
      return { text: `Moving to ${targetName}…`, tone: "busy", action: null };
    }
    case "copied": {
      return { text: `Copying to ${targetName}…`, tone: "busy", action: null };
    }
    case "committed": {
      return { text: `Moved to ${targetName}`, tone: "done", action: "open" };
    }
    case "failed": {
      const reason = view.reason ?? "no reason was given";

      return { text: `The move failed: ${reason}`, tone: "failed", action: "try-again" };
    }
    case "unknown": {
      return {
        text: `Waiting for ${targetName} to finish the move`,
        tone: "waiting",
        action: "cancel",
      };
    }
  }
}

export function isSettled(view: TransferView): boolean {
  return view.state === "committed" || view.state === "failed";
}

import type { Reconciled } from "../../contract/conversation/reconcile-contract.ts";
import type { CommandStatus } from "../../contract/run/command-contract.ts";

export function recoveryLines(recovery: Reconciled, status: CommandStatus): string[] {
  switch (recovery.outcome) {
    case "not_started":
      return ["Never reached the agent (checked its history)"];
    case "completed":
      return [
        "Finished while Markhor was down (recovered from the agent's history)",
        recovery.evidence,
      ];
    case "interrupted":
      return ["Stopped when Markhor restarted", recovery.evidence];
    case "unknown":
      return status === "cancelled"
        ? ["It may have run before it was cancelled", recovery.evidence]
        : [];
  }
}

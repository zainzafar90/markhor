import type { ApprovalStatus } from "../contract/run/approval-contract.ts";
import type { ModelChange } from "../models/model-change.ts";

export type ImplementStep = "wait" | "send" | "failed";

/* plan goes off only on a confirmed allow */
export function turnsPlanOff(previous: ApprovalStatus | null, current: ApprovalStatus): boolean {
  return previous === "pending" && current === "allowed";
}

/* the message waits for plan off to save */
export function implementStep(shown: string, change: ModelChange): ImplementStep {
  if (change.kind === "failed") {
    return "failed";
  }

  if (change.kind === "idle" && shown === "off") {
    return "send";
  }

  return "wait";
}

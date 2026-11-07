import type { Block } from "../contract/run/block-contract.ts";
import type { SendChoice } from "../steer/steer-gate.ts";
import { sendApprovalDecision, type DecisionOptions } from "./approval-decision.ts";

export const DECLINE_HINT = "Send to decline with feedback";

export type DeclineOutcome = { kind: "declined" } | { kind: "failed"; message: string };

export function pendingApprovalIds(blocks: readonly Block[]): string[] {
  return blocks.flatMap((block) =>
    block.kind === "approval" && block.status === "pending" ? [block.approval_id] : [],
  );
}

/* the server declines steers, not queued sends */
export function approvalsToDecline(choice: SendChoice, pending: readonly string[]): string[] {
  return choice.kind === "queue" ? [...pending] : [];
}

/* first failure stops the send */
export async function declineApprovals(
  options: DecisionOptions,
  approvalIds: readonly string[],
): Promise<DeclineOutcome> {
  for (const approvalId of approvalIds) {
    const outcome = await sendApprovalDecision(options, approvalId, "deny");

    if (outcome.kind === "failed") {
      return { kind: "failed", message: outcome.message };
    }
  }

  return { kind: "declined" };
}

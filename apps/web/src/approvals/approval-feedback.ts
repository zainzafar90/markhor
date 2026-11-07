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

export type DeclineGate = { current: boolean };

/* repeat calls while one runs are dropped */
export async function declineThenSend(input: {
  options: DecisionOptions;
  gate: DeclineGate;
  ids: readonly string[];
  setBusy(busy: boolean): void;
  send(): void;
  fail(message: string): void;
}): Promise<void> {
  if (input.gate.current) {
    return;
  }

  input.gate.current = true;
  input.setBusy(true);

  let outcome: DeclineOutcome;

  try {
    outcome = await declineApprovals(input.options, input.ids);
  } finally {
    input.gate.current = false;
    input.setBusy(false);
  }

  if (outcome.kind === "failed") {
    input.fail(outcome.message);

    return;
  }

  input.send();
}

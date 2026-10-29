import type { PendingAsk } from "../contract/conversation-outcome-contract.ts";

/* what a needs-you chat waits on */
export type ChatAsk =
  | { kind: "approval"; approvalId: string; summary: string }
  | { kind: "question"; summary: string };

export function askFromSummary(pending: PendingAsk): ChatAsk {
  if (pending.kind === "approval") {
    return { kind: "approval", approvalId: pending.approval_id, summary: pending.summary };
  }

  return { kind: "question", summary: pending.summary };
}

/* fetched detail wins for the same approval */
export function resolveAsk(fromRow: ChatAsk | undefined, fetched: ChatAsk | null): ChatAsk | null {
  if (fromRow?.kind === "approval" && fetched?.kind === "approval") {
    return fromRow.approvalId === fetched.approvalId ? fetched : fromRow;
  }

  return fromRow ?? fetched;
}

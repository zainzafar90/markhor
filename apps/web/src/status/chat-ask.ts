import type { PendingAsk } from "../contract/conversation-outcome-contract.ts";

/* what a Needs you chat is waiting on */
export type ChatAsk =
  | { kind: "approval"; approvalId: string; summary: string }
  | { kind: "question"; summary: string };

export function askFromSummary(pending: PendingAsk): ChatAsk {
  if (pending.kind === "approval") {
    return { kind: "approval", approvalId: pending.approval_id, summary: pending.summary };
  }

  return { kind: "question", summary: pending.summary };
}

/* the summary's ask wins; the fetched one serves older servers */
export function resolveAsk(fromRow: ChatAsk | undefined, fetched: ChatAsk | null): ChatAsk | null {
  return fromRow ?? fetched;
}

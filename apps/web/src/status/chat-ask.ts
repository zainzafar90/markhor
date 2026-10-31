import type { PendingAsk } from "../contract/conversation/conversation-outcome-contract.ts";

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

/* fetched detail wins; the label shows while loading */
export function resolveAsk(fromRow: ChatAsk | undefined, fetched: ChatAsk | null): ChatAsk | null {
  return fetched ?? fromRow ?? null;
}

export type AskView = { ask: ChatAsk | null; decidable: boolean };

/* every decision surface reads this; the label alone never decides */
export function askView(fromRow: ChatAsk | undefined, fetched: ChatAsk | null): AskView {
  return { ask: resolveAsk(fromRow, fetched), decidable: canDecide(fetched) };
}

/* never a blind yes: needs the fetched approval */
export function canDecide(fetched: ChatAsk | null): boolean {
  return fetched?.kind === "approval";
}

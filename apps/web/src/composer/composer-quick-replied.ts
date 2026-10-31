import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { chatStatus } from "../status/chat-status.ts";

type ReplySummary = Pick<ConversationSummary, "output_seq" | "status" | "attention"> &
  Partial<Pick<ConversationSummary, "last_run_outcome">>;

export function hasReplied(summary: { output_seq: number } | null): boolean {
  return summary !== null && summary.output_seq > 0;
}

/* chips answer a finished reply, not an open ask or a failed run */
export function offersQuickReply(summary: ReplySummary | null): boolean {
  if (summary === null || !hasReplied(summary)) {
    return false;
  }

  /* unread true: a seen failed run still counts */
  const status = chatStatus({
    status: summary.status,
    attention: summary.attention,
    unread: true,
    outcome: summary.last_run_outcome?.status ?? null,
  });

  return status !== "needs_you" && status !== "failed";
}

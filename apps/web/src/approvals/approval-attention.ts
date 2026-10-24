import { useEffect } from "react";

import type { ConversationSummary } from "../contract/conversation-contract.ts";

const BASE_TITLE = "Zenro";

/* dispatch_unknown also needs attention, but pauses */
export function needsApproval(summary: ConversationSummary): boolean {
  return summary.status === "needs_attention" && summary.queue_paused_reason === null;
}

export function attentionTitle(pending: number): string {
  return pending > 0 ? `(${pending}) ${BASE_TITLE}` : BASE_TITLE;
}

export function useApprovalTitle(conversations: readonly ConversationSummary[]): void {
  const pending = conversations.filter(needsApproval).length;

  useEffect(() => {
    document.title = attentionTitle(pending);
  }, [pending]);
}

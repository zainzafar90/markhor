import { useEffect } from "react";

import type { ConversationSummary } from "../contract/conversation-contract.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";

const BASE_TITLE = "Zenro";

/* dispatch_unknown also needs attention, but pauses */
export function awaitsUser(summary: ConversationSummary): boolean {
  return summary.status === "needs_attention" && summary.queue_paused_reason === null;
}

/* the summary can't tell; a loaded chat can */
export function attentionLabel(store: TranscriptStore | undefined): string {
  const newest = store?.blocks.newestAwaiting() ?? null;
  const isQuestion = newest !== null && store?.blocks.get(newest)?.kind === "question";

  return isQuestion ? "Needs answer" : "Needs approval";
}

export function attentionTitle(pending: number): string {
  return pending > 0 ? `(${pending}) ${BASE_TITLE}` : BASE_TITLE;
}

export function useAttentionTitle(conversations: readonly ConversationSummary[]): void {
  const pending = conversations.filter((item) => item.attention !== null).length;

  useEffect(() => {
    document.title = attentionTitle(pending);
  }, [pending]);
}

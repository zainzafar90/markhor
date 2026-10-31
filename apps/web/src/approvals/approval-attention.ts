import { useEffect } from "react";

import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";

const BASE_TITLE = "Markhor";

export function attentionTitle(pending: number): string {
  return pending > 0 ? `(${pending}) ${BASE_TITLE}` : BASE_TITLE;
}

export function useAttentionTitle(conversations: readonly ConversationSummary[]): void {
  const pending = conversations.filter((item) => item.attention !== null).length;

  useEffect(() => {
    document.title = attentionTitle(pending);
  }, [pending]);
}

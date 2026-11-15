import { useQuery } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { compactChat } from "../context/compact-chat.ts";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import type { ComposerText } from "../composer/use-composer-text.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { cacheNoticeText } from "./cache-notice-text.ts";
import {
  compactsBeforeSending,
  idleCompactionText,
  skipIdleCompactionOnce,
} from "./idle-compaction-decision.ts";
import { idleCompactionQuery } from "./idle-compaction-queries.ts";
import { useCacheNotice } from "./use-cache-notice.ts";
import "./cache-notice.css";

/* one quiet line above the composer */
export function CacheNotice(props: {
  store: TranscriptStore;
  summary: ConversationSummary | null;
  draft: ComposerText;
}): ReactElement | null {
  const session = useAppSession();
  const { notice, dismiss } = useCacheNotice(props.summary, props.draft);
  const mode = useQuery(idleCompactionQuery(session)).data?.mode;
  const [failure, setFailure] = useState<string | null>(null);

  if (notice === null || props.summary === null) {
    return null;
  }

  if (compactsBeforeSending(mode, props.summary.harness, notice)) {
    return (
      <div className="cache-notice" role="status" data-testid="cache-notice">
        <span className="cache-notice-text">{idleCompactionText(notice)}</span>
        <span className="cache-notice-actions">
          <button
            type="button"
            className="link-button"
            onClick={() => {
              skipIdleCompactionOnce(props.store.conversationId);
              dismiss();
            }}
          >
            Send without compacting
          </button>
        </span>
      </div>
    );
  }

  function compactFirst(): void {
    const result = compactChat(session, props.store);

    if (result.kind === "failed") {
      setFailure(result.message);

      return;
    }

    dismiss();
  }

  return (
    <div className="cache-notice" role="status" data-testid="cache-notice">
      <span className="cache-notice-text">{failure ?? cacheNoticeText(notice, mode)}</span>
      <span className="cache-notice-actions">
        <button type="button" className="link-button" onClick={compactFirst}>
          Compact first
        </button>
        <button type="button" className="link-button" onClick={dismiss}>
          Dismiss
        </button>
      </span>
    </div>
  );
}

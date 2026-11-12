import { useEffect, useState, useSyncExternalStore } from "react";

import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { seenTarget } from "../conversations/chat-marks.ts";
import {
  type SeenAttempt,
  seenDelay,
  settleAttempt,
  startAttempt,
} from "../conversations/seen-attempt.ts";
import { useChatMarks } from "../conversations/use-chat-marks.ts";
import { useShownThrough } from "../transcript/view/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";

function subscribeVisibility(listener: () => void): () => void {
  document.addEventListener("visibilitychange", listener);
  return () => document.removeEventListener("visibilitychange", listener);
}

function isVisible(): boolean {
  return document.visibilityState === "visible";
}

/* output on screen counts as seen everywhere */
export function useMarkSeen(
  envKey: string,
  conversationId: string,
  summary: ConversationSummary | null,
  store: TranscriptStore,
): void {
  const mark = useChatMarks();
  const visible = useSyncExternalStore(subscribeVisibility, isVisible);
  const shown = useShownThrough(store, summary?.output_seq ?? null);
  const target = summary === null ? null : seenTarget(summary, visible, shown);
  const [attempt, setAttempt] = useState<SeenAttempt | null>(null);

  useEffect(() => {
    if (target === null) {
      return;
    }

    const delay = seenDelay(attempt, target);

    if (delay === null) {
      return;
    }

    const timer = window.setTimeout(() => {
      setAttempt(startAttempt(attempt, target));
      void mark(envKey, conversationId, { mark: "seen", seq: target }).then((saved) =>
        setAttempt((current) => settleAttempt(current, target, saved)),
      );
    }, delay);

    return () => window.clearTimeout(timer);
  }, [attempt, envKey, conversationId, target, mark]);
}

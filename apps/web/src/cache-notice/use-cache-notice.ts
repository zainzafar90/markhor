import { useEffect, useState } from "react";

import { useNow } from "../conversations/use-now.ts";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import type { ComposerText } from "../composer/use-composer-text.ts";
import { cacheNoticeFor, type CacheNotice } from "./cache-notice-decision.ts";

/* chat id to the lastModelAt waved away */
const DISMISSED = new Map<string, string>();

export type CacheNoticeView = { notice: CacheNotice | null; dismiss(): void };

/* focused or typed in, once */
function useEngaged(draft: ComposerText): boolean {
  const [engaged, setEngaged] = useState(false);
  const { input } = draft;

  useEffect(() => {
    const field = input.current;

    if (field === null) {
      return;
    }

    const engage = (): void => setEngaged(true);

    field.addEventListener("focus", engage);

    if (document.activeElement === field) {
      engage();
    }

    return () => field.removeEventListener("focus", engage);
  }, [input]);

  return engaged || draft.text.length > 0;
}

export function useCacheNotice(
  summary: ConversationSummary | null,
  draft: ComposerText,
): CacheNoticeView {
  const engaged = useEngaged(draft);
  const now = useNow();
  const [, refresh] = useState(0);

  if (summary === null || !engaged) {
    return { notice: null, dismiss: () => undefined };
  }

  const { conversation_id: id, last_model_at: lastModelAt } = summary;
  const notice = cacheNoticeFor({
    harness: summary.harness,
    lastModelAt,
    contextTokens: summary.context_tokens,
    now,
    dismissedFor: DISMISSED.get(id) ?? null,
  });

  return {
    notice,
    dismiss: () => {
      if (lastModelAt !== undefined) {
        DISMISSED.set(id, lastModelAt);
      }

      refresh((count) => count + 1);
    },
  };
}

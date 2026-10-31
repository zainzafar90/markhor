import { useState } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";

/* warms the chat's transcript; the id is fixed per mounted column */
export function useMemberStore(
  session: AppSession,
  conversationId: string,
): TranscriptStore | null {
  const [store] = useState<TranscriptStore | null>(() => {
    void session.sync.preload(conversationId);

    return session.sync.peek(conversationId) ?? null;
  });

  return store;
}

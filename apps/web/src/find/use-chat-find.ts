import { useEffect, useMemo } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { createFindStore } from "./find-store.ts";
import type { FindStore } from "./find-types.ts";
import { watchFindQuery } from "./find-handoff.ts";
import { useFindHotkey } from "./use-find-hotkey.ts";

/* fast typing settles this long before a request */
const DEBOUNCE_MS = 60;
/* slow keys are likely the last */
const QUICK_MS = 20;
/* one retry, past a quick server restart */
const RETRY_MS = 400;
/* older-window recounts wait this long between requests */
const MISSED_REFRESH_MS = 500;

/* one per open chat; switching starts fresh */
export function useChatFind(store: TranscriptStore): FindStore {
  const session = useAppSession();
  const find = useMemo(
    () =>
      createFindStore(store.conversationId, store.blocks, {
        api: session.api,
        onUnauthorized: session.reportUnauthorized,
        retryMs: RETRY_MS,
        debounceMs: DEBOUNCE_MS,
        quickMs: QUICK_MS,
        missed: { watch: store.subscribeMissed, refreshMs: MISSED_REFRESH_MS },
      }),
    [store, session],
  );

  useEffect(() => () => find.dispose(), [find]);
  useEffect(
    () =>
      watchFindQuery(store.conversationId, (query) => {
        find.open();
        find.setQuery(query);
      }),
    [find, store.conversationId],
  );
  useFindHotkey(find);

  return find;
}

import { useCallback, useMemo, useSyncExternalStore } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { SearchInput } from "./project-search-queries.ts";
import { readSaved, savedKey, writeSaved } from "./project-search-saved.ts";
import { createProjectSearchStore, type SearchView } from "./project-search-store.ts";

export type ProjectSearch = {
  view: SearchView;
  setInput(input: SearchInput): void;
  retry(): void;
};

/* one live search per open panel; closing aborts it and keeps the query */
export function useProjectSearch(envKey: string, conversationId: string): ProjectSearch {
  const session = useAppSession();
  const key = savedKey(envKey, conversationId);
  const store = useMemo(
    () =>
      createProjectSearchStore(
        { api: session.api, onUnauthorized: session.reportUnauthorized },
        conversationId,
        readSaved(key),
      ),
    [session, conversationId, key],
  );

  /* work starts on subscribe and stops on unsubscribe, so StrictMode is safe */
  const subscribe = useCallback(
    (listener: () => void) => {
      const stopView = store.subscribe(listener);
      const stopSave = store.subscribe(() => {
        const { input, results } = store.view();

        writeSaved(key, { input, results });
      });

      store.start();

      return () => {
        stopView();
        stopSave();
        store.stop();
      };
    },
    [store, key],
  );
  const view = useSyncExternalStore(subscribe, store.view);

  return { view, setInput: store.setInput, retry: store.retry };
}

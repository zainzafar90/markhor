import { useCallback, useMemo, useSyncExternalStore } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { fileIndex, type FileIndex } from "../file-links/file-link-scan.ts";
import { useFolderListing } from "../files/use-folder-files.ts";
import type { SearchInput } from "./project-search-queries.ts";
import { readSaved, savedKey, writeSaved } from "./project-search-saved.ts";
import { createProjectSearchStore, type SearchView } from "./project-search-store.ts";

type ProjectSearch = {
  view: SearchView;
  setInput(input: SearchInput): void;
  retry(): void;
};

/* closing aborts the search, keeps the query */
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

  /* start on subscribe, stop on unsubscribe: StrictMode-safe */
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

/* loads once there are hits to link */
export function useProjectSearchFiles(conversationId: string, hasHits: boolean): FileIndex | null {
  const { files, root } = useFolderListing(conversationId, hasHits);

  return useMemo(() => (files && root ? fileIndex(root, files) : null), [files, root]);
}

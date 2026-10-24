import { useEffect, useState, useSyncExternalStore } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { createSearchClient, type SearchClient, type SearchState } from "./search-client.ts";

export type SearchBox = {
  state: SearchState;
  update: SearchClient["update"];
  retry: SearchClient["retry"];
};

export function useSearch(): SearchBox {
  const session = useAppSession();
  const [client] = useState(() =>
    createSearchClient({
      search: session.api.search,
      timers: {
        setTimeout: (run, ms) => window.setTimeout(run, ms),
        clearTimeout: (handle) => window.clearTimeout(Number(handle)),
      },
      onUnauthorized: session.reportUnauthorized,
    }),
  );
  const state = useSyncExternalStore(client.subscribe, client.state);

  useEffect(() => () => client.dispose(), [client]);

  return { state, update: client.update, retry: client.retry };
}

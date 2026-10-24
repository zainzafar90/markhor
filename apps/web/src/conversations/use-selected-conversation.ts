import { useCallback, useSyncExternalStore } from "react";

import { VIEW_PARAMS } from "../shell/use-main-view.ts";

const PARAM = "c";

function subscribe(listener: () => void): () => void {
  window.addEventListener("popstate", listener);
  return () => window.removeEventListener("popstate", listener);
}

function readSelected(): string | null {
  return new URLSearchParams(window.location.search).get(PARAM);
}

/* the open conversation lives in the URL */
export function useSelectedConversation(): [string | null, (id: string) => void] {
  const selected = useSyncExternalStore(subscribe, readSelected);

  const select = useCallback((id: string) => {
    const params = new URLSearchParams(window.location.search);

    params.set(PARAM, id);
    VIEW_PARAMS.forEach((key) => params.delete(key));
    window.history.pushState(null, "", `${window.location.pathname}?${params}`);
    window.dispatchEvent(new PopStateEvent("popstate"));
  }, []);

  return [selected, select];
}

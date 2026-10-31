import { useSyncExternalStore } from "react";

import { VIEW_PARAMS } from "../shell/use-main-view.ts";

const PARAM = "c";

function subscribe(listener: () => void): () => void {
  window.addEventListener("popstate", listener);
  return () => window.removeEventListener("popstate", listener);
}

function readSelected(): string | null {
  return new URLSearchParams(window.location.search).get(PARAM);
}

/* the chat on screen; null under another view */
export function openChatId(): string | null {
  const params = new URLSearchParams(window.location.search);

  return VIEW_PARAMS.some((key) => params.has(key)) ? null : params.get(PARAM);
}

export function selectConversation(id: string): void {
  const params = new URLSearchParams(window.location.search);

  params.set(PARAM, id);
  VIEW_PARAMS.forEach((key) => params.delete(key));
  window.history.pushState(null, "", `${window.location.pathname}?${params}`);
  window.dispatchEvent(new PopStateEvent("popstate"));
}

/* no history entry; Back would land on this again */
export function autoSelectConversation(id: string): void {
  const params = new URLSearchParams(window.location.search);

  params.set(PARAM, id);
  window.history.replaceState(window.history.state, "", `${window.location.pathname}?${params}`);
  window.dispatchEvent(new PopStateEvent("popstate"));
}

/* the open conversation lives in the URL */
export function useSelectedConversation(): [string | null, (id: string) => void] {
  return [useSyncExternalStore(subscribe, readSelected), selectConversation];
}

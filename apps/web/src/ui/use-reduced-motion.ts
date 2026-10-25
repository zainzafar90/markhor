import { useSyncExternalStore } from "react";

let query: MediaQueryList | null = null;

/* one list: streamed text rerenders often */
function reducedQuery(): MediaQueryList {
  query ??= window.matchMedia("(prefers-reduced-motion: reduce)");
  return query;
}

function subscribe(listener: () => void): () => void {
  const list = reducedQuery();

  list.addEventListener("change", listener);
  return () => list.removeEventListener("change", listener);
}

export function prefersReducedMotion(): boolean {
  return reducedQuery().matches;
}

/* follows the setting live, not just at mount */
export function useReducedMotion(): boolean {
  return useSyncExternalStore(subscribe, prefersReducedMotion);
}

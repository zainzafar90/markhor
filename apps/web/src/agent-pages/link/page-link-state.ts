import type { PageLink } from "./page-api.ts";

export type PageLinkState =
  | { kind: "idle" }
  | { kind: "loading" }
  | { kind: "ready"; link: PageLink; deadline: number }
  | { kind: "failed"; message: string };

export type Settled = { key: string; value: PageLinkState };

/* an answer for another request is stale */
export function pageLinkAt(key: string | null, settled: Settled | null): PageLinkState {
  if (key === null) {
    return { kind: "idle" };
  }

  return settled?.key === key ? settled.value : { kind: "loading" };
}

export function readyState(link: PageLink, nowMs: number = Date.now()): PageLinkState {
  return { kind: "ready", link, deadline: nowMs + link.expiresInSecs * 1_000 };
}

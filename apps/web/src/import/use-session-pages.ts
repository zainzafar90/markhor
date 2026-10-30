import { useInfiniteQuery } from "@tanstack/react-query";

import { failureMessage } from "../api/markhor-api.ts";
import type { AppSession } from "../app/app-session.ts";
import type { Harness } from "../contract/harness-contract.ts";
import type { SessionList, SessionRow } from "../contract/session-import-contract.ts";
import { sessionsKey } from "../environments/env-query-keys.ts";

export type SessionPages =
  | { kind: "loading" }
  | { kind: "failed"; message: string; retry(): void }
  | {
      kind: "ready";
      host: string;
      rows: SessionRow[];
      more: (() => void) | null;
      loadingMore: boolean;
    };

const FIRST_PAGE: string | null = null;

/* newest first; the server pages by cursor */
export function useSessionPages(
  session: AppSession,
  projectId: string,
  harness: Harness,
): SessionPages {
  const query = useInfiniteQuery({
    queryKey: sessionsKey(session.environment.key, projectId, harness),
    initialPageParam: FIRST_PAGE,
    queryFn: async ({ pageParam }): Promise<SessionList> => {
      const result = await session.api.listSessions(projectId, harness, pageParam);

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      return result.value;
    },
    getNextPageParam: (last) => last.next_cursor,
  });

  if (query.isPending) {
    return { kind: "loading" };
  }

  if (query.isError) {
    return { kind: "failed", message: query.error.message, retry: () => void query.refetch() };
  }

  const pages = query.data.pages;

  return {
    kind: "ready",
    host: pages[0]?.host ?? "this server",
    rows: pages.flatMap((page) => page.sessions),
    more: query.hasNextPage ? () => void query.fetchNextPage() : null,
    loadingMore: query.isFetchingNextPage,
  };
}

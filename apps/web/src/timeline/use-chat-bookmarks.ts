import { useQuery } from "@tanstack/react-query";
import { useMemo } from "react";

import { apiValue } from "../api/api-value.ts";
import { useAppSession } from "../app/app-context.tsx";
import { bookmarksKey } from "../environments/env-query-keys.ts";
import { bookmarkItems } from "../palette/palette-bookmarks.ts";
import type { PaletteItem } from "../palette/palette-item.ts";

/* idle: nobody asked for this chat's bookmarks */
export type BookmarksLoad =
  | { kind: "idle" }
  | { kind: "loading" }
  | { kind: "failed"; message: string }
  | { kind: "ready" };

export type ChatBookmarks = { items: readonly PaletteItem[]; load: BookmarksLoad; retry(): void };

/* refreshed by the bookmark event, so no timer */
export function useChatBookmarks(conversationId: string | null, wanted: boolean): ChatBookmarks {
  const session = useAppSession();
  const envKey = session.environment.key;
  const active = wanted && conversationId !== null;
  const query = useQuery({
    queryKey: bookmarksKey(envKey, conversationId ?? ""),
    queryFn: () => apiValue(session, session.api.listBookmarks(conversationId ?? "")),
    enabled: active,
    staleTime: Infinity,
    retry: false,
  });
  const entries = query.data?.bookmarks;
  const items = useMemo(
    () => (entries && conversationId ? bookmarkItems(entries, envKey, conversationId) : []),
    [entries, envKey, conversationId],
  );
  let load: BookmarksLoad = { kind: "idle" };

  if (query.error) {
    load = { kind: "failed", message: query.error.message };
  } else if (entries) {
    load = { kind: "ready" };
  } else if (active) {
    load = { kind: "loading" };
  }

  return { items, load, retry: () => void query.refetch() };
}

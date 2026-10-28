import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { useEffect, useMemo, useSyncExternalStore } from "react";

import { apiValue } from "../api/api-value.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { TimelineTurns } from "../contract/timeline-contract.ts";
import { timelineTurnsKey } from "../environments/env-query-keys.ts";
import type { BlockIndex } from "../transcript/transcript-blocks.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { loadedTimeline } from "./timeline-loaded.ts";

export type TurnsState =
  | { kind: "hidden" }
  | { kind: "loading" }
  | { kind: "failed"; message: string }
  | { kind: "ready"; turns: TimelineTurns };

/* newest loaded prompt; queued count, like the server */
function newestUserOrdinal(blocks: BlockIndex): number {
  const order = blocks.order();

  for (let index = order.length - 1; index >= 0; index -= 1) {
    const block = blocks.get(order[index] ?? "");

    if (block?.kind === "user_text") {
      return block.ordinal;
    }
  }

  return 0;
}

/* refetches only when a newer prompt arrives */
export function useTimelineTurns(store: TranscriptStore, slots: number): TurnsState {
  const session = useAppSession();
  const conversationId = store.conversationId;
  const query = useQuery({
    queryKey: timelineTurnsKey(session.environment.key, conversationId, slots),
    enabled: slots > 0,
    staleTime: Infinity,
    placeholderData: keepPreviousData,
    queryFn: () => apiValue(session, session.api.listTurns(conversationId, slots)),
  });
  const last = query.data?.last_ordinal;
  const { refetch } = query;
  const order = useSyncExternalStore(store.blocks.subscribeOrder, store.blocks.order);
  const fallback = useMemo(
    () =>
      loadedTimeline(
        order.flatMap((id) => store.blocks.get(id) ?? []),
        slots,
        session.sync.snapshot().environment?.environment_id ?? "",
      ),
    [order, slots, store, session],
  );

  useEffect(() => {
    if (last === undefined) {
      return;
    }

    return store.blocks.subscribeOrder(() => {
      if (newestUserOrdinal(store.blocks) > last) {
        void refetch({ cancelRefetch: false });
      }
    });
  }, [store, last, refetch]);

  if (slots <= 0) {
    return { kind: "hidden" };
  }

  if (query.data !== undefined) {
    return { kind: "ready", turns: query.data };
  }

  if (fallback.turns > 0 && (query.isError || query.fetchStatus === "paused")) {
    return { kind: "ready", turns: fallback };
  }

  return query.isError ? { kind: "failed", message: query.error.message } : { kind: "loading" };
}

import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { useEffect } from "react";

import { apiValue } from "../api/api-value.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { TimelineTurns } from "../contract/conversation/timeline-contract.ts";
import { timelineTurnsKey } from "../environments/env-query-keys.ts";
import type { BlockIndex } from "../transcript/store/transcript-blocks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { useLoadedTimeline } from "./use-loaded-timeline.ts";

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
  const fallback = useLoadedTimeline(
    store,
    slots,
    query.data === undefined && (query.isError || query.fetchStatus === "paused"),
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

  if (fallback !== null && fallback.turns > 0) {
    return { kind: "ready", turns: fallback };
  }

  return query.isError ? { kind: "failed", message: query.error.message } : { kind: "loading" };
}

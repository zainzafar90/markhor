import { useQuery } from "@tanstack/react-query";
import { useEffect } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { chatKey } from "../../environments/env-query-keys.ts";

const runStartKey = chatKey("deck-run-start");

/* when the running turn began; null until the server says */
export function useDeckRunStart(row: ChatRow, working: boolean): number | null {
  const session = useAppSession();
  const query = useQuery({
    queryKey: runStartKey(row.envKey, row.id),
    enabled: working,
    staleTime: Number.POSITIVE_INFINITY,
    queryFn: async (): Promise<number | null> => {
      const result = await session.api.getBlocks(row.id, null);

      if (result.kind !== "ok") {
        return null;
      }

      const at = Date.parse(result.value.active_run?.started_at ?? "");

      return Number.isNaN(at) ? null : at;
    },
  });
  const { refetch } = query;

  /* a new run is a new start */
  useEffect(() => {
    if (working) {
      void refetch();
    }
  }, [working, refetch]);

  return working ? (query.data ?? null) : null;
}

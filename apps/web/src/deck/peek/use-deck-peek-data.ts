import { useQuery } from "@tanstack/react-query";
import { useEffect, useMemo, useRef } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { askView } from "../../status/chat-ask.ts";
import {
  peekQuery,
  peekRefreshDelay,
  type PeekData,
  type PeekActivity,
} from "./deck-peek-queries.ts";

export type { PeekData } from "./deck-peek-queries.ts";

export type PeekView = PeekData & { decidable: boolean };

/* decidable only with the fetched ask */
export function usePeekData(row: ChatRow): { data: PeekView | undefined; error: Error | null } {
  const session = useAppSession();
  const query = useQuery(peekQuery(row, session));
  const { id, envKey, lastActivityAt, status } = row;
  const previous = useRef<PeekActivity>({ id, envKey, lastActivityAt, status });
  const { refetch, data: fetched, error } = query;
  const data = useMemo(
    () => (fetched === undefined ? undefined : { ...fetched, ...askView(row.ask, fetched.ask) }),
    [fetched, row.ask],
  );

  useEffect(() => {
    const activity = { id, envKey, lastActivityAt, status };
    const delay = peekRefreshDelay(previous.current, activity);

    previous.current = activity;

    if (delay === null) {
      return;
    }

    if (delay === 0) {
      void refetch();
      return;
    }

    const timer = window.setTimeout(() => void refetch({ cancelRefetch: false }), delay);

    return () => window.clearTimeout(timer);
  }, [id, envKey, lastActivityAt, status, refetch]);

  return { data, error };
}

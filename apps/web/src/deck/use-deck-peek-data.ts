import { useQuery, type UseQueryResult } from "@tanstack/react-query";
import { useEffect, useRef } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import {
  peekQuery,
  peekRefreshDelay,
  type PeekData,
  type PeekActivity,
} from "./deck-peek-query.ts";

export type { PeekData } from "./deck-peek-query.ts";

export function usePeekData(row: ChatRow): UseQueryResult<PeekData> {
  const session = useAppSession();
  const query = useQuery(peekQuery(row, session));
  const { id, envKey, lastActivityAt, status } = row;
  const previous = useRef<PeekActivity>({ id, envKey, lastActivityAt, status });
  const { refetch } = query;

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

  return query;
}

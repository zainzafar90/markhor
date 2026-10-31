import type { QueryClient } from "@tanstack/react-query";

import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import { turnDiffsKey } from "../environments/env-query-keys.ts";
import { createThrottle, type Throttle } from "../transcript/activity/activity-throttle.ts";

/* "So far" reads the folder, so it is capped at one read per 2 s */
export const SO_FAR_GAP_MS = 2_000;

/* idle chats cost one map entry; a hidden pane refetches nothing */
export function createSoFarRefresher(
  refresh: (conversationId: string) => void,
  gapMs: number = SO_FAR_GAP_MS,
): (event: MarkhorEvent | null) => void {
  const throttles = new Map<string, Throttle>();

  return (event) => {
    if (event?.type !== "run.tool_result" || event.conversation_id === null) {
      return;
    }

    const chat = event.conversation_id;
    const throttle = throttles.get(chat) ?? createThrottle(() => refresh(chat), gapMs);

    throttles.set(chat, throttle);
    throttle.call();
  };
}

/* only open panes refetch; closed ones are marked stale */
export function soFarRefresher(
  client: QueryClient,
  envKey: string,
): (event: MarkhorEvent | null) => void {
  return createSoFarRefresher((chat) => {
    void client.invalidateQueries({
      queryKey: turnDiffsKey(envKey, chat),
      predicate: (query) => query.queryKey.at(-1) === "now",
    });
  });
}

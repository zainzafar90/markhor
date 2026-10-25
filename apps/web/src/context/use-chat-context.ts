import { useQuery } from "@tanstack/react-query";

import { useAppSession } from "../app/app-context.tsx";
import { chatUsageQuery } from "../usage/usage-queries.ts";
import { contextMeter, type ContextMeter } from "./context-meter-model.ts";

/* runs null: not loaded, failed, or unlisted */
export type ChatContext = { meter: ContextMeter; runs: number | null; failed: boolean };

/* shares the chat usage cache; run events refresh it */
export function useChatContext(conversationId: string, listed: boolean): ChatContext {
  const query = useQuery({
    ...chatUsageQuery(useAppSession(), conversationId),
    enabled: listed,
  });
  const data = query.data;

  return {
    meter: contextMeter(data?.context ?? null),
    runs: data?.runs ?? null,
    failed: query.isError && data === undefined,
  };
}

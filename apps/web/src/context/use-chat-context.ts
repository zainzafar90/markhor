import { useQuery } from "@tanstack/react-query";

import { useAppSession } from "../app/app-context.tsx";
import type { McpServerState } from "../contract/agent/mcp-server-contract.ts";
import type { TokenCounts } from "../contract/agent/usage-contract.ts";
import { chatUsageQuery } from "../usage/usage-queries.ts";
import { contextMeter, type ContextMeter } from "./context-meter-model.ts";

/* runs null: not loaded, failed, or unlisted */
type ChatContext = {
  meter: ContextMeter;
  runs: number | null;
  counts: TokenCounts | null;
  mcpServers: McpServerState[];
  failed: boolean;
};

/* shares the usage cache; run events refresh it */
export function useChatContext(conversationId: string, listed: boolean): ChatContext {
  const query = useQuery({
    ...chatUsageQuery(useAppSession(), conversationId),
    enabled: listed,
  });
  const data = query.data;

  return {
    meter: contextMeter(data?.context ?? null),
    runs: data?.runs ?? null,
    counts: data?.context ? data.counts : null,
    mcpServers: data?.mcp_servers ?? [],
    failed: query.isError && data === undefined,
  };
}

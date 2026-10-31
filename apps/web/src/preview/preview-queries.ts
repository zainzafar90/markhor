import type { Query, QueryClient } from "@tanstack/react-query";

import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import type { PreviewServers } from "../contract/workspace/preview-contract.ts";
import { chatKey } from "../environments/env-query-keys.ts";
import type { PreviewScan, ScanPace } from "./preview-scan-pace.ts";

export const previewScanKey = chatKey("preview");

export const previewServersKey = chatKey("preview-servers");

const SERVERS_EVERY_MS = 15_000;

type ServerScan = PreviewServers & { emptyScans: number };

/* the chat's own slow check, for the dev server chip */
export function previewServersQuery(session: AppSession, conversationId: string) {
  const queryKey = previewServersKey(session.environment.key, conversationId);

  return {
    queryKey,
    queryFn: async ({ client }: { client: QueryClient }): Promise<ServerScan> => {
      const servers = await apiValue(session, session.api.listPreviewServers(conversationId));
      const previous = client.getQueryState<ServerScan>(queryKey);
      const emptyScans = previous?.status === "success" ? (previous.data?.emptyScans ?? 0) : 0;

      return {
        ...servers,
        emptyScans: servers.servers.length === 0 ? emptyScans + 1 : 0,
      };
    },
    staleTime: SERVERS_EVERY_MS,
    refetchInterval: (query: Query<ServerScan>) =>
      query.state.status === "success" && (query.state.data?.emptyScans ?? 0) >= 3
        ? 60_000
        : SERVERS_EVERY_MS,
    retry: false,
  };
}

/* the scan timer lives with the pane */
export function previewScanQuery(session: AppSession, conversationId: string, pace: ScanPace) {
  return {
    queryKey: previewScanKey(session.environment.key, conversationId),
    queryFn: async (): Promise<PreviewScan> => {
      const [servers, slots] = await Promise.all([
        apiValue(session, session.api.listPreviewServers(conversationId)),
        apiValue(session, session.api.listPreviewSlots(conversationId)),
      ]);
      const scan = { servers, slots };

      pace.observe(scan);

      return scan;
    },
    staleTime: 0,
    refetchInterval: () => pace.intervalMs(),
  };
}

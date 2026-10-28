import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import { chatKey } from "../environments/env-query-keys.ts";
import type { PreviewScan, ScanPace } from "./preview-scan-pace.ts";

export const previewScanKey = chatKey("preview");

export const previewServersKey = chatKey("preview-servers");

const SERVERS_EVERY_MS = 15_000;

/* the chat's own slow check, for the dev server chip */
export function previewServersQuery(session: AppSession, conversationId: string) {
  return {
    queryKey: previewServersKey(session.environment.key, conversationId),
    queryFn: () => apiValue(session, session.api.listPreviewServers(conversationId)),
    refetchInterval: SERVERS_EVERY_MS,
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

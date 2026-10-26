import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import type { PreviewServers, PreviewSlots } from "../contract/preview-contract.ts";
import { chatKey } from "../environments/env-query-keys.ts";

/* the scan timer lives with the pane */
export const SCAN_EVERY_MS = 2_000;

export type PreviewScan = { servers: PreviewServers; slots: PreviewSlots };

export const previewScanKey = chatKey("preview");

export function previewScanQuery(session: AppSession, conversationId: string) {
  return {
    queryKey: previewScanKey(session.environment.key, conversationId),
    queryFn: async (): Promise<PreviewScan> => {
      const [servers, slots] = await Promise.all([
        apiValue(session, session.api.listPreviewServers(conversationId)),
        apiValue(session, session.api.listPreviewSlots(conversationId)),
      ]);

      return { servers, slots };
    },
    staleTime: 0,
    refetchInterval: SCAN_EVERY_MS,
  };
}

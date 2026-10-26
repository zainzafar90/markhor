import { failureMessage, type ApiResult } from "../api/zenro-api.ts";
import type { AppSession } from "../app/app-session.ts";
import type { PreviewServers, PreviewSlots } from "../contract/preview-contract.ts";
import { envRootKey } from "../environments/env-query-keys.ts";

/* the pane's one clock: a scan every 2 s, only while the pane is mounted */
export const SCAN_EVERY_MS = 2_000;

export type PreviewScan = { servers: PreviewServers; slots: PreviewSlots };

export function previewScanKey(envKey: string, conversationId: string): readonly unknown[] {
  return [...envRootKey(envKey), "preview", conversationId];
}

function valueOf<T>(session: AppSession, result: ApiResult<T>): T {
  if (result.kind !== "ok") {
    throw new Error(failureMessage(result, session.reportUnauthorized));
  }

  return result.value;
}

export function previewScanQuery(session: AppSession, conversationId: string) {
  return {
    queryKey: previewScanKey(session.environment.key, conversationId),
    queryFn: async (): Promise<PreviewScan> => {
      const [servers, slots] = await Promise.all([
        session.api.listPreviewServers(conversationId),
        session.api.listPreviewSlots(conversationId),
      ]);

      return { servers: valueOf(session, servers), slots: valueOf(session, slots) };
    },
    staleTime: 0,
    refetchInterval: SCAN_EVERY_MS,
  };
}

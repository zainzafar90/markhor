import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import { envRootKey } from "../environments/env-query-keys.ts";

export function resendPreviewQuery(session: AppSession, conversationId: string, blockId: string) {
  return {
    queryKey: [...envRootKey(session.environment.key), "resend-preview", conversationId, blockId],
    queryFn: () => apiValue(session, session.api.previewRewind(conversationId, blockId)),
    retry: false,
  };
}

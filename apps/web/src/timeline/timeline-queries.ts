import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import { turnPreviewKey } from "../environments/env-query-keys.ts";

export function turnPreviewQuery(session: AppSession, conversationId: string, ordinal: number) {
  return {
    queryKey: turnPreviewKey(session.environment.key, conversationId, ordinal),
    queryFn: () => apiValue(session, session.api.turnPreview(conversationId, ordinal)),
  };
}

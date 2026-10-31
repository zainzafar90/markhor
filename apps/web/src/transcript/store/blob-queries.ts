import { apiValue } from "../../api/api-value.ts";
import type { AppSession } from "../../app/app-session.ts";
import { envRootKey } from "../../environments/env-query-keys.ts";

export function blobQuery(session: AppSession, blobId: string) {
  return {
    queryKey: [...envRootKey(session.environment.key), "blob", blobId],
    queryFn: () => apiValue(session, session.api.getBlob(blobId)),
    staleTime: Infinity,
  };
}

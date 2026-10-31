import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import { familyKey } from "../environments/env-query-keys.ts";

export function fileEditsKey(envKey: string): readonly unknown[] {
  return familyKey(envKey, "file-edits");
}

export function fileEditsQuery(session: AppSession) {
  return {
    queryKey: fileEditsKey(session.environment.key),
    queryFn: () => apiValue(session, session.api.getFileEdits()),
  };
}

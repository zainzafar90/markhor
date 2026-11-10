import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import { familyKey } from "../environments/env-query-keys.ts";
import type { TailnetHttps } from "./tailnet-contract.ts";

export function tailnetKey(envKey: string): readonly unknown[] {
  return familyKey(envKey, "tailnet-https");
}

/* each read runs the CLI */
export function tailnetQuery(session: AppSession) {
  return {
    queryKey: tailnetKey(session.environment.key),
    queryFn: (): Promise<TailnetHttps> => apiValue(session, session.api.getTailnetHttps()),
    staleTime: 60_000,
    refetchOnWindowFocus: false,
    retry: false,
  };
}

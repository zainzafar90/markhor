import type { DiffReply } from "../contract/git/git-contract.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import type { AppSession } from "../app/app-session.ts";
import { diffKey } from "../environments/env-query-keys.ts";

/* a typed refusal stays data, not a thrown error */
export type DiffLoad =
  | { kind: "ok"; diff: DiffReply }
  | { kind: "failed"; result: Exclude<ApiResult<DiffReply>, { kind: "ok" }> };

export function diffQuery(session: AppSession, conversationId: string) {
  return {
    queryKey: diffKey(session.environment.key, conversationId),
    queryFn: async (): Promise<DiffLoad> => {
      const result = await session.api.getDiff(conversationId);

      if (result.kind === "ok") {
        return { kind: "ok", diff: result.value };
      }

      if (result.kind === "rejected" && result.status === 401) {
        session.reportUnauthorized();
      }

      return { kind: "failed", result };
    },
  };
}

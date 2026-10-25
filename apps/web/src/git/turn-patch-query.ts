import type { QueryFunctionContext } from "@tanstack/react-query";

import type { AppSession } from "../app/app-session.ts";
import type { DiffPatch } from "../contract/git-contract.ts";
import type { TurnUntil } from "../contract/turn-diff-contract.ts";
import type { TurnFile, TurnPatchReply } from "../contract/turn-patch-contract.ts";
import { turnPatchKey } from "../environments/env-query-keys.ts";
import { untilKey } from "./diff-scope.ts";
import { refused, type Failed } from "./turn-load.ts";

/* all a patch read needs of the session */
export type PatchSession = Pick<AppSession, "api" | "environment" | "reportUnauthorized">;

/* what a patch is read against: the list's turn, stop and end tree */
export type PatchSpan = { runId: string; until: TurnUntil; tree: string };

export type TurnPatchLoad = { kind: "ok"; patch: DiffPatch } | Failed<TurnPatchReply>;

/* a patch is fixed for its tree, so it never goes stale; dropping the query aborts the request */
export function turnPatchQuery(
  session: PatchSession,
  conversationId: string,
  span: PatchSpan,
  file: TurnFile,
) {
  const key = { runId: span.runId, until: untilKey(span.until), tree: span.tree };

  return {
    queryKey: turnPatchKey(session.environment.key, conversationId, key, file.path),
    staleTime: Number.POSITIVE_INFINITY,
    queryFn: async ({ signal }: QueryFunctionContext): Promise<TurnPatchLoad> => {
      const request = {
        path: file.path,
        oldPath: file.old_path,
        tree: span.until.kind === "now" ? span.tree : null,
      };
      const result = await session.api.getTurnPatch(
        conversationId,
        span.runId,
        span.until,
        request,
        signal,
      );

      return result.kind === "ok"
        ? { kind: "ok", patch: result.value.patch }
        : refused(session, result);
    },
  };
}

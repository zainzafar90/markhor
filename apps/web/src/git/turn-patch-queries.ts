import type { QueryFunctionContext } from "@tanstack/react-query";

import type { AppSession } from "../app/app-session.ts";
import type { DiffPatch } from "../contract/git/git-contract.ts";
import type { TurnUntil } from "../contract/git/turn-diff-contract.ts";
import type { TurnFile, TurnPatchReply } from "../contract/git/turn-patch-contract.ts";
import { turnPatchKey } from "../environments/env-query-keys.ts";
import { untilKey } from "./diff-scope.ts";
import { settled, type Failed } from "./turn-load.ts";

/* all a patch read needs of the session */
export type PatchSession = Pick<AppSession, "api" | "environment" | "reportUnauthorized">;

export type PatchSpan = { runId: string; until: TurnUntil; tree: string };

type TurnPatchLoad = { kind: "ok"; patch: DiffPatch } | Failed<TurnPatchReply>;

/* patch fixed per tree: never stale; unmount aborts */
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
        ...(file.path_hex !== undefined && { pathHex: file.path_hex }),
        ...(file.old_path_hex !== undefined && { oldPathHex: file.old_path_hex }),
      };
      const result = await session.api.getTurnPatch(
        conversationId,
        span.runId,
        span.until,
        request,
        signal,
      );

      return settled(session, result, (value) => ({ kind: "ok", patch: value.patch }));
    },
  };
}

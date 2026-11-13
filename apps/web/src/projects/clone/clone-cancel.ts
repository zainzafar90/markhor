import type { ApiResult } from "../../api/api-result.ts";
import { workspaceErrorCopy } from "../../errors/workspace-error-copy.ts";

export function cancelProblem(result: ApiResult<null>, envLabel: string): string | null {
  return result.kind === "ok"
    ? null
    : `Could not cancel. ${workspaceErrorCopy(result, { envLabel })}`;
}

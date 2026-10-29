import type { Failure } from "../../errors/workspace-error-copy.ts";
import { workspaceErrorCopy } from "../../errors/workspace-error-copy.ts";

/* the server's own words for a refusal; its reasons are the answer */
export function refusalText(failure: Failure, envLabel: string): string {
  if (failure.kind === "rejected" && failure.error.error !== "unauthorized") {
    return failure.error.message;
  }

  return workspaceErrorCopy(failure, { envLabel });
}

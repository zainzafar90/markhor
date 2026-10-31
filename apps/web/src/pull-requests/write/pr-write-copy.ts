import {
  workspaceErrorCopy,
  type CopyContext,
  type Failure,
} from "../../errors/workspace-error-copy.ts";

export const UNKNOWN_OUTCOME = "Couldn't confirm it was posted. Check the PR before sending again.";

export type WriteFailure = { kind: "failed"; message: string; unknown: boolean };

/* a timeout or lost reply is an unknown outcome; the draft stays */
export function writeFailure(failure: Failure, context: CopyContext): WriteFailure {
  if (failure.kind === "unknown") {
    return { kind: "failed", message: UNKNOWN_OUTCOME, unknown: true };
  }

  if (failure.error.error === "gh_timeout" || failure.error.error === "peer_no_reply") {
    return { kind: "failed", message: UNKNOWN_OUTCOME, unknown: true };
  }

  return { kind: "failed", message: workspaceErrorCopy(failure, context), unknown: false };
}

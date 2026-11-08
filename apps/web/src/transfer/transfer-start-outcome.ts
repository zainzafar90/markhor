import type { ApiResult } from "../api/api-result.ts";
import type { TransferView } from "../contract/transfer/transfer-contract.ts";
import { lostReplyLead, workspaceErrorCopy, type Failure } from "../errors/workspace-error-copy.ts";

const HUB = { envLabel: "the hub" };

export function failureText(result: Failure): string {
  return workspaceErrorCopy(result, HUB);
}

type StartOutcome =
  | { kind: "tracking"; view: TransferView }
  /* keepId: hub may hold the move; reuse id */
  | { kind: "failed"; message: string; keepId: boolean };

/* rejection is definite; lost reply is not */
export function startOutcome(result: ApiResult<TransferView>): StartOutcome {
  if (result.kind === "ok") {
    return { kind: "tracking", view: result.value };
  }

  if (result.kind === "unknown") {
    return {
      kind: "failed",
      message: `${lostReplyLead(result, "the hub")}. The move may have started; trying again is safe.`,
      keepId: true,
    };
  }

  if (result.error.error === "transfer_id_conflict") {
    return { kind: "failed", message: "That move was already used. Try again.", keepId: false };
  }

  return { kind: "failed", message: failureText(result), keepId: false };
}

export type RunState =
  | { kind: "idle" }
  /* reading a move already running on hub */
  | { kind: "loading" }
  | { kind: "starting" }
  /* recover: id of the unreadable move */
  | { kind: "failed"; message: string; recover: string | null }
  | { kind: "tracking"; view: TransferView; problem: string | null };

export function readFailure(transferId: string, message: string): RunState & { kind: "failed" } {
  return { kind: "failed", message, recover: transferId };
}

export function startFailure(message: string): RunState & { kind: "failed" } {
  return { kind: "failed", message, recover: null };
}

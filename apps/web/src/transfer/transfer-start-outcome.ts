import type { ApiResult } from "../api/markhor-api.ts";
import type { TransferView } from "../contract/transfer/transfer-contract.ts";
import { lostReplyLead, workspaceErrorCopy, type Failure } from "../errors/workspace-error-copy.ts";

const HUB = { envLabel: "the hub" };

/* plain words for a refusal or a lost reply */
export function failureText(result: Failure): string {
  return workspaceErrorCopy(result, HUB);
}

export type StartOutcome =
  | { kind: "tracking"; view: TransferView }
  /* keepId: the hub may have the move, so a retry reuses the id */
  | { kind: "failed"; message: string; keepId: boolean };

/* a rejection is definite; a lost reply is not, so the id stays */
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

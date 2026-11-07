import type { MarkhorApi } from "../api/markhor-api.ts";
import type { ApiResult } from "../api/api-result.ts";
import type { SteerQueued } from "../contract/run/queue-edit-contract.ts";
import type { OkReply } from "../contract/conversation/reply-contract.ts";
import { decideSendReply, type SendDecision } from "../send/send-decision.ts";
import { retrySteer, type RetryDeps } from "./steer-submit.ts";

type QueuedSteer = {
  rowCommandId: string;
  /* the row's text, or its edit box's */
  text: string;
  runId: string;
};

export type QueuedSteerOutcome =
  | { kind: "steered" }
  | { kind: "mismatch"; message: string }
  | { kind: "refused"; message: string }
  | { kind: "unconfirmed"; message: string };

const MISMATCH = "That turn ended first. Your message is still queued.";

/* no receipt: the ok reply is proof */
function decideSteerReply(result: ApiResult<OkReply>, attempt: number): SendDecision {
  if (result.kind === "ok") {
    return { kind: "accepted", status: "steering" };
  }

  return decideSendReply(result, attempt, "");
}

/* one atomic call: the server moves the row */
export async function steerQueued(
  deps: RetryDeps & { api: Pick<MarkhorApi, "steerQueued"> },
  row: QueuedSteer,
  environmentId: string,
): Promise<QueuedSteerOutcome> {
  const body: SteerQueued = {
    expected_run_id: row.runId,
    expected_environment_id: environmentId,
    text: row.text,
  };
  const outcome = await retrySteer(
    deps,
    async (attempt) =>
      decideSteerReply(await deps.api.steerQueued(row.rowCommandId, body), attempt),
    MISMATCH,
  );

  return outcome.kind === "stored" ? { kind: "steered" } : outcome;
}

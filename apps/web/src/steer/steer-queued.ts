import { uuidV7 } from "../api/uuid-v7.ts";
import { describeFailure, type ZenroApi } from "../api/zenro-api.ts";
import { steerCommand, submitSteer, type SteerDeps } from "./steer-submit.ts";

export type QueuedSteer = {
  conversationId: string;
  rowCommandId: string;
  text: string;
  runId: string;
};

export type QueuedSteerOutcome =
  | { kind: "steered" }
  | { kind: "failed"; message: string }
  | { kind: "copy_left"; message: string };

/* steer first; the row leaves only once stored */
export async function steerQueued(
  deps: SteerDeps & { api: Pick<ZenroApi, "submitCommand" | "resolveCommand"> },
  row: QueuedSteer,
  environmentId: string,
): Promise<QueuedSteerOutcome> {
  const command = steerCommand({
    commandId: uuidV7(),
    text: row.text,
    model: null,
    runId: row.runId,
    environmentId,
  });
  const outcome = await submitSteer(deps, row.conversationId, command);

  if (outcome.kind !== "stored") {
    return { kind: "failed", message: outcome.message };
  }

  const cancelled = await deps.api.resolveCommand(row.rowCommandId, { action: "cancel" });

  if (cancelled.kind !== "ok") {
    const message = `Steered, but the queued copy is still here (${describeFailure(cancelled)}). Remove it.`;

    return { kind: "copy_left", message };
  }

  return { kind: "steered" };
}

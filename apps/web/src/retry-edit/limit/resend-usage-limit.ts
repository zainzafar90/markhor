import type { Block } from "../../contract/run/block-contract.ts";
import { runStatusBlockId } from "../../contract/run/block-ids.ts";
import type { ResumeOffer } from "../../contract/schedule/schedule-task-contract.ts";

/* user blocks carry no run id; the run's status block names the turn */
export function failedRunOfTurn(
  block: Extract<Block, { kind: "user_text" }>,
  offer: ResumeOffer | null,
  lookup: (blockId: string) => Block | undefined,
): string | null {
  if (block.status !== "failed" || offer === null) {
    return null;
  }

  const run = lookup(runStatusBlockId(offer.run_id));

  return run?.kind === "run_status" && run.command_id === block.command_id ? offer.run_id : null;
}

import type { RunStarted } from "../../contract/run/run-basic-event-contract.ts";

/* empty for older events */
export function ranBy(started: RunStarted): {
  ran_by?: { harness: NonNullable<RunStarted["harness"]>; acp_agent?: string; model?: string };
} {
  const { harness, acp_agent, model } = started;

  if (harness === undefined) {
    return {};
  }

  return { ran_by: { harness, ...(acp_agent === undefined ? {} : { acp_agent }), model } };
}

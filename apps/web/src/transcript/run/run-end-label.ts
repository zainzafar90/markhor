import type { EndReason, RunEnded } from "../../contract/run/run-end-contract.ts";

const REASON_LABELS: Record<EndReason, string> = {
  rate_limit: "rate limited",
  usage_limit: "usage limit",
  overloaded: "overloaded",
  signed_out: "signed out",
  context_full: "context full",
  aborted: "stopped by the agent",
};

/* terse headline for a failed or stopped run */
export function runEndLabel(ended: RunEnded): string {
  const headline = ended.status === "failed" ? "Run failed" : "Run interrupted";

  return ended.reason === undefined ? headline : `${headline} · ${REASON_LABELS[ended.reason]}`;
}

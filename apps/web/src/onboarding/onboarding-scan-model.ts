import type { AgentCliView } from "../contract/agent/agent-cli-contract.ts";
import type { MachineScan } from "./onboarding-agents-model.ts";
import type { MachinePlan } from "./onboarding-machines-model.ts";

/* after this a pending scan says so, and the user may go on */
export const SLOW_SCAN_MS = 5_000;

export type QueryFacts = {
  status: "pending" | "error" | "success";
  agents: readonly AgentCliView[] | undefined;
  error: string | null;
  rescanning: boolean;
  slow: boolean;
};

export function scanOf(plan: MachinePlan, query: QueryFacts): MachineScan {
  if (plan === "asleep") {
    return { kind: "asleep" };
  }

  if (plan === "unreachable") {
    return { kind: "unreachable", message: "Can't reach this machine" };
  }

  if (query.agents !== undefined) {
    return { kind: "found", agents: query.agents, rescanning: query.rescanning };
  }

  if (query.status === "error") {
    return { kind: "unreachable", message: query.error ?? "The scan failed" };
  }

  return { kind: "checking", slow: query.slow };
}

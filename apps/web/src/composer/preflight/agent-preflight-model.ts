import type { AgentCliList, AgentCliStatus } from "../../contract/agent/agent-cli-contract.ts";
import type { Harness } from "../../contract/agent/harness-contract.ts";
import { HARNESS_LABEL } from "../../harness/harness-choice.ts";

export type AgentPreflight = { text: string; fix: string | null };

const STATUS_TEXT: Record<Exclude<AgentCliStatus, "ready" | "unknown">, string> = {
  not_installed: "is not installed on this machine.",
  too_old: "is older than Markhor supports.",
  signed_out: "is signed out.",
};

/* cached list only; unknown and ready stay silent */
export function agentPreflight(
  list: AgentCliList | undefined,
  harness: Harness | null,
): AgentPreflight | null {
  const view = harness === null ? undefined : list?.agents.find((a) => a.harness === harness);

  if (view === undefined || view.status === "ready" || view.status === "unknown") {
    return null;
  }

  const fix = view.fix?.trim() ?? "";

  return {
    text: `${HARNESS_LABEL[view.harness]} ${STATUS_TEXT[view.status]}`,
    fix: fix === "" ? null : fix,
  };
}

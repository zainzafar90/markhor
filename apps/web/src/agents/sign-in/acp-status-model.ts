import type { AcpAgent, AcpAgentReach } from "../../contract/agent/acp-agent-contract.ts";
import type { Tone } from "../agent-card-model.ts";

const REACH_LABEL: Record<AcpAgentReach, string> = {
  untried: "Not used yet",
  reachable: "Reachable",
  failed: "Last launch failed",
};

const REACH_TONE: Record<AcpAgentReach, Tone> = {
  untried: "muted",
  reachable: "ok",
  failed: "bad",
};

/* null: an older server sent no status */
export function acpStatusChip(agent: AcpAgent): { label: string; tone: Tone } | null {
  if (agent.status === undefined) {
    return null;
  }

  return { label: REACH_LABEL[agent.status.reach], tone: REACH_TONE[agent.status.reach] };
}

export function acpVersionLine(agent: AcpAgent): string {
  return agent.status?.version ?? "Not reported";
}

export function acpFailureLine(agent: AcpAgent): string | null {
  return agent.status?.reach === "failed" ? (agent.status.failure ?? null) : null;
}

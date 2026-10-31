import type { AcpAgent } from "../contract/agent/acp-agent-contract.ts";
import { ANTIGRAVITY_ID, type AntigravityView } from "../contract/agent/antigravity-contract.ts";

/* idle: set up, status unchecked */
export type LampState = "ready" | "update" | "signed-out" | "idle" | "off";

export type AcpEntry = { id: string; label: string; lamp: LampState };

export const ACP_STATUS = "Configured";

export function antigravityLamp(view: AntigravityView): LampState {
  switch (view.status) {
    case "ready": {
      return "ready";
    }
    case "signed_out":
    case "signing_in": {
      return "signed-out";
    }
    case "unsupported":
    case "not_installed":
    case "installing":
    case "unknown": {
      return "off";
    }
  }
}

/* the server lists configured ACP agents; Antigravity has its own state */
export function acpEntries(
  agents: readonly AcpAgent[],
  antigravity: AntigravityView | undefined,
): AcpEntry[] {
  const others = agents
    .filter((agent) => agent.id !== ANTIGRAVITY_ID)
    .map((agent): AcpEntry => ({ id: agent.id, label: agent.label, lamp: "idle" }));

  return antigravity === undefined
    ? others
    : [...others, { id: ANTIGRAVITY_ID, label: "Antigravity", lamp: antigravityLamp(antigravity) }];
}

/* rows drawn here; Antigravity has its own row */
export function plainAcp(entries: readonly AcpEntry[]): AcpEntry[] {
  return entries.filter((entry) => entry.id !== ANTIGRAVITY_ID);
}

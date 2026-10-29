import type { AgentCliView } from "../../../contract/agent-cli-contract.ts";
import type { Harness } from "../../../contract/harness-contract.ts";
import type { Machine } from "../../onboarding-agents-model.ts";

export type LampState = "ready" | "attention" | "off";

export const DOCK_AGENTS = ["claude", "codex", "opencode", "pi"] as const;

export type DockAgent = (typeof DOCK_AGENTS)[number];

const RANK: Record<LampState, number> = { off: 0, attention: 1, ready: 2 };

/* green only when ready; unknown is not a claim, so it stays dark */
export function lampOf(view: AgentCliView | undefined): LampState {
  if (view === undefined) {
    return "off";
  }

  switch (view.status) {
    case "ready": {
      return view.enabled ? "ready" : "attention";
    }
    case "signed_out":
    case "too_old": {
      return "attention";
    }
    case "not_installed":
    case "unknown": {
      return "off";
    }
  }
}

export function seated(state: LampState): boolean {
  return state !== "off";
}

function viewOf(machines: readonly Machine[], harness: Harness): LampState {
  return machines.reduce<LampState>((best, machine) => {
    if (machine.scan.kind !== "found") {
      return best;
    }

    const state = lampOf(machine.scan.agents.find((view) => view.harness === harness));

    return RANK[state] > RANK[best] ? state : best;
  }, "off");
}

/* the best state of each agent across the machines that answered */
export function dockLamps(machines: readonly Machine[]): LampState[] {
  return DOCK_AGENTS.map((agent) => viewOf(machines, agent));
}

export function lampLabel(agent: string, state: LampState): string {
  switch (state) {
    case "ready": {
      return `${agent} is ready`;
    }
    case "attention": {
      return `${agent} needs attention`;
    }
    case "off": {
      return `${agent} is not available`;
    }
  }
}

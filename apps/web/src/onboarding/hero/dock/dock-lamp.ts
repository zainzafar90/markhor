import type { AgentCliView } from "../../../contract/agent-cli-contract.ts";
import type { Harness } from "../../../contract/harness-contract.ts";
import type { Machine } from "../../onboarding-agents-model.ts";

export type LampState = "ready" | "update" | "signed-out" | "off";

export const DOCK_AGENTS = ["claude", "codex", "opencode", "pi"] as const;

export type DockAgent = (typeof DOCK_AGENTS)[number];

const RANK: Record<LampState, number> = { off: 0, "signed-out": 1, update: 2, ready: 3 };

/* green only when ready; unknown is not a claim, so it stays dark */
export function lampOf(view: AgentCliView | undefined): LampState {
  if (view === undefined) {
    return "off";
  }

  switch (view.status) {
    case "ready": {
      return view.enabled ? "ready" : "update";
    }
    case "signed_out": {
      return "signed-out";
    }
    case "too_old": {
      return "update";
    }
    case "not_installed":
    case "unknown": {
      return "off";
    }
  }
}

/* the colour a lamp shows; both amber states look alike */
export function lampLook(state: LampState): "ready" | "amber" | "off" {
  if (state === "off" || state === "ready") {
    return state;
  }

  return "amber";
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
    case "update": {
      return `${agent} needs an update`;
    }
    case "signed-out": {
      return `${agent} is signed out`;
    }
    case "off": {
      return `${agent} is not available`;
    }
  }
}

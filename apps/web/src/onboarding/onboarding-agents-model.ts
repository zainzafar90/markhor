import { statusFacts } from "../agents/agent-card-model.ts";
import type { AgentCliView } from "../contract/agent-cli-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import type { AcpEntry } from "./onboarding-acp-model.ts";
import { NO_AGENT_REASON } from "./onboarding-copy.ts";

export type MachineScan =
  | { kind: "asleep" }
  | { kind: "unreachable"; message: string }
  | { kind: "checking"; slow: boolean }
  /* rescanning keeps the old rows on screen */
  | { kind: "found"; agents: readonly AgentCliView[]; rescanning: boolean };

export type Machine = {
  key: string;
  label: string;
  scan: MachineScan;
  /* ACP agents the machine reports */
  acp: readonly AcpEntry[];
};

export type RowAction =
  | { kind: "none" }
  | { kind: "sign-in"; command: string }
  | { kind: "update" }
  | { kind: "install"; command: string };

export type AgentRow = { status: string; action: RowAction };

const NONE: RowAction = { kind: "none" };

function statusOf(view: AgentCliView): string {
  if (view.status === "too_old") {
    return "Too old";
  }

  if (view.status === "ready" && !view.enabled) {
    return "Ready, but not enabled on this server";
  }

  return statusFacts(view).label;
}

function actionOf(view: AgentCliView): RowAction {
  switch (view.status) {
    case "signed_out": {
      return { kind: "sign-in", command: view.login_command };
    }
    case "too_old": {
      return { kind: "update" };
    }
    case "not_installed": {
      /* off PATH: fix note shows repair */
      return view.install_command === null || view.off_path_at !== null
        ? NONE
        : { kind: "install", command: view.install_command };
    }
    case "ready":
    case "unknown": {
      return NONE;
    }
  }
}

export type AgentRing = "done" | "needs_you" | "queued";

/* the ring beside a row: ready, wants you, or an empty socket */
export function agentRing(view: AgentCliView): AgentRing {
  switch (view.status) {
    case "ready": {
      return view.enabled ? "done" : "needs_you";
    }
    case "signed_out":
    case "too_old": {
      return "needs_you";
    }
    case "not_installed":
    case "unknown": {
      return "queued";
    }
  }
}

export function rowOf(view: AgentCliView): AgentRow {
  return { status: statusOf(view), action: actionOf(view) };
}

export function readyAgents(machine: Machine): readonly AgentCliView[] {
  return machine.scan.kind === "found"
    ? machine.scan.agents.filter((view) => view.status === "ready" && view.enabled)
    : [];
}

/* each ready agent once, across machines */
export function readyHarnesses(machines: readonly Machine[]): Harness[] {
  return [...new Set(machines.flatMap(readyAgents).map((view) => view.harness))];
}

export type AgentsSummary = { value: string; reason: string | null };

/* start never blocks; the agents row explains itself */
export function agentsSummary(machines: readonly Machine[]): AgentsSummary {
  const ready = machines.reduce((total, machine) => total + readyAgents(machine).length, 0);

  if (ready > 0) {
    return { value: `${ready} ${ready === 1 ? "agent" : "agents"} ready`, reason: null };
  }

  if (machines.some((machine) => machine.scan.kind === "checking")) {
    return { value: "Checking…", reason: null };
  }

  return { value: "None ready", reason: NO_AGENT_REASON };
}

export function joinNames(names: readonly string[]): string {
  const last = names.at(-1);

  if (names.length < 2 || last === undefined) {
    return names.join("");
  }

  return `${names.slice(0, -1).join(", ")} and ${last}`;
}

export function installedNames(agents: readonly AgentCliView[]): string[] {
  return agents
    .filter((view) => view.binary_path !== null)
    .map((view) => HARNESS_LABEL[view.harness]);
}

const NAMED_MAX = 3;

export function foundNames(machine: Machine): string[] {
  const agents = machine.scan.kind === "found" ? machine.scan.agents : [];
  const acp = machine.acp.filter((entry) => entry.lamp !== "off").map((entry) => entry.label);

  return [...installedNames(agents), ...acp];
}

export function foundCount(machine: Machine): number {
  return foundNames(machine).length;
}

export function agentsLine(machine: Machine): string {
  const { scan, label } = machine;

  switch (scan.kind) {
    case "asleep": {
      return `${label} is asleep. Wake it to check its agents.`;
    }
    case "unreachable": {
      return `Can't reach ${label}.`;
    }
    case "checking": {
      return scan.slow ? `Still checking ${label}…` : `Looking for agents on ${label}…`;
    }
    case "found": {
      const count = foundCount(machine);

      if (count === 0) {
        return `No agents found on ${label}.`;
      }

      return count > NAMED_MAX
        ? `Found ${count} agents on ${label}.`
        : `Found ${joinNames(foundNames(machine))} on ${label}. Sign in to any you want to use.`;
    }
  }
}

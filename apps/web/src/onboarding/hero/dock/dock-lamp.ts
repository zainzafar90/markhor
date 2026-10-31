import type { AgentCliView } from "../../../contract/agent/agent-cli-contract.ts";
import { acpKey, HARNESS_LABEL } from "../../../harness/harness-choice.ts";
import type { Machine } from "../../onboarding-agents-model.ts";

/* idle: set up, status unchecked; seated with a dark lamp */
export type LampState = "ready" | "update" | "signed-out" | "idle" | "off";

export type DockEntry = { key: string; label: string; lamp: LampState };

const RANK: Record<LampState, number> = { off: 0, idle: 1, "signed-out": 2, update: 3, ready: 4 };

export const DOCK_SOCKETS = 10;

const EMPTY_SOCKET: DockEntry = { key: "", label: "", lamp: "off" };

/* one size for everyone; spare sockets stay dark */
export function withEmptySockets(entries: readonly DockEntry[]): readonly DockEntry[] {
  const spare = Math.max(DOCK_SOCKETS - entries.length, 0);

  return [...entries, ...Array.from({ length: spare }, () => EMPTY_SOCKET)];
}

/* shown until a scan answers, so the dock is never empty */
const WAITING: readonly DockEntry[] = (["claude", "codex", "opencode", "pi"] as const).map(
  (harness) => ({ key: harness, label: HARNESS_LABEL[harness], lamp: "off" }),
);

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
  switch (state) {
    case "ready": {
      return "ready";
    }
    case "off":
    case "idle": {
      return "off";
    }
    case "update":
    case "signed-out": {
      return "amber";
    }
  }
}

export function seated(state: LampState): boolean {
  return state !== "off";
}

function add(into: Map<string, DockEntry>, entry: DockEntry): void {
  const held = into.get(entry.key);

  if (held === undefined || RANK[entry.lamp] > RANK[held.lamp]) {
    into.set(entry.key, entry);
  }
}

function builtIn(view: AgentCliView): DockEntry | null {
  if (view.harness === "acp" || view.harness === "fake") {
    return null;
  }

  return { key: view.harness, label: HARNESS_LABEL[view.harness], lamp: lampOf(view) };
}

/* every agent the answering machines report, best state each */
export function dockEntries(machines: readonly Machine[]): readonly DockEntry[] {
  const entries = new Map<string, DockEntry>();
  const acps = new Map<string, DockEntry>();

  for (const machine of machines) {
    if (machine.scan.kind !== "found") {
      continue;
    }

    for (const view of machine.scan.agents) {
      const entry = builtIn(view);

      if (entry !== null) {
        add(entries, entry);
      }
    }

    for (const acp of machine.acp) {
      add(acps, { key: acpKey(acp.id), label: acp.label, lamp: acp.lamp });
    }
  }

  const all = [...entries.values(), ...acps.values()];

  return all.length === 0 ? WAITING : all;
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
    case "idle": {
      return `${agent} is set up`;
    }
    case "off": {
      return `${agent} is not available`;
    }
  }
}

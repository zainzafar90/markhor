import type { Harness } from "../contract/harness-contract.ts";
import type { MenuItem } from "../ui/menu.tsx";
import {
  isUndoTarget,
  switchItems,
  type AgentChoice,
  type SwitchInput,
} from "./handoff-picker-items.ts";

export type AgentTab = {
  key: string;
  harness: Harness;
  acpAgent: string | null;
  label: string;
  current: boolean;
  /* another agent's models; the first is its default */
  rows: readonly MenuItem[];
  fresh: MenuItem | null;
};

const UNDO_LABEL = "Undo the switch";

function modelRows(agent: AgentChoice, items: readonly MenuItem[], undo: boolean): MenuItem[] {
  const prefix = `${agent.label} · `;
  const firstLabel = undo ? UNDO_LABEL : "Default";

  return items.map((item, index) => ({
    ...item,
    label: index === 0 ? firstLabel : item.label.replace(prefix, ""),
    hint: item.hint === UNDO_LABEL ? undefined : item.hint,
  }));
}

function agentTab(input: SwitchInput, agent: AgentChoice): AgentTab | null {
  const items = switchItems({ ...input, agents: [agent] });
  const first = items[0];

  if (first === undefined) {
    return null;
  }

  const current = first.checked === true;
  const fresh = current ? items[1] : undefined;

  return {
    key: first.id,
    harness: agent.harness,
    acpAgent: agent.acp_agent ?? null,
    label: agent.label,
    current,
    rows: current ? [] : modelRows(agent, items, isUndoTarget(input, agent)),
    fresh: fresh === undefined || fresh.disabled === true ? null : fresh,
  };
}

/* one tab per agent and account, built from the switch menu's rows */
export function agentTabs(input: SwitchInput): AgentTab[] {
  return input.agents.flatMap((agent) => agentTab(input, agent) ?? []);
}

const ACCOUNT_SEPARATOR = " · ";

export type AgentGroup = {
  key: string;
  harness: Harness;
  acpAgent: string | null;
  label: string;
  current: boolean;
  tabs: readonly AgentTab[];
};

/* accounts of one agent share a rail icon */
export function agentGroups(tabs: readonly AgentTab[]): AgentGroup[] {
  const groups = new Map<string, AgentTab[]>();

  for (const tab of tabs) {
    const key = `${tab.harness}:${tab.acpAgent ?? ""}`;

    groups.set(key, [...(groups.get(key) ?? []), tab]);
  }

  return [...groups].flatMap(([key, members]) => {
    const first = members[0];

    return first === undefined
      ? []
      : [
          {
            key,
            harness: first.harness,
            acpAgent: first.acpAgent,
            label: first.label.split(ACCOUNT_SEPARATOR)[0] ?? first.label,
            current: members.some((tab) => tab.current),
            tabs: members,
          },
        ];
  });
}

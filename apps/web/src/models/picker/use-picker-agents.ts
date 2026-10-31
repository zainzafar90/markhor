import { useMemo, useState } from "react";

import { agentGroups, type AgentGroup, type AgentTab } from "../../handoff/handoff-agent-tabs.ts";
import { rowsFromSwitchItems, type MoreRows } from "./model-picker-sections.ts";

export type PickerAgents = {
  groups: readonly AgentGroup[];
  shownKey: string;
  /* set while browsing an agent the chat is not on */
  other: AgentGroup | null;
  more: readonly MoreRows[];
  /* why moving is blocked right now */
  blocked: string | null;
  view(key: string): void;
};

function blockedReason(group: AgentGroup | undefined): string | null {
  const rows = group?.tabs.flatMap((tab) => tab.rows) ?? [];

  return rows.find((row) => row.disabled === true)?.hint ?? null;
}

function moreRows(group: AgentGroup | undefined): MoreRows[] {
  return (group?.tabs ?? [])
    .filter((tab) => !tab.current)
    .map((tab) => ({ key: tab.key, label: tab.label, rows: rowsFromSwitchItems(tab.rows) }));
}

export function usePickerAgents(tabs: readonly AgentTab[]): PickerAgents {
  const [viewing, setViewing] = useState<string | null>(null);
  const groups = useMemo(() => agentGroups(tabs), [tabs]);
  const group = groups.find((each) => each.key === viewing) ?? groups.find((each) => each.current);
  const more = useMemo(() => moreRows(group), [group]);

  return {
    groups,
    shownKey: group?.key ?? "",
    other: group !== undefined && !group.current ? group : null,
    more,
    blocked: blockedReason(group),
    view: setViewing,
  };
}

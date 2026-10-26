import type { ChatGroupView } from "../contract/chat-group-contract.ts";
import type { SidebarItem } from "../conversations/sidebar-items.ts";

export type GroupsByEnv = ReadonlyMap<string, readonly ChatGroupView[]>;

type RowItem = Extract<SidebarItem, { kind: "row" }>;

type Shown = { envKey: string; group: ChatGroupView; rows: RowItem[] };

export function groupFoldKey(groupId: string): string {
  return `group:${groupId}`;
}

function chatKey(envKey: string, conversationId: string): string {
  return `${envKey}\n${conversationId}`;
}

function memberIndex(groups: GroupsByEnv): Map<string, { envKey: string; group: ChatGroupView }> {
  const index = new Map<string, { envKey: string; group: ChatGroupView }>();

  for (const [envKey, list] of groups) {
    for (const group of list) {
      group.members.forEach((member) =>
        index.set(chatKey(envKey, member.conversation_id), { envKey, group }),
      );
    }
  }

  return index;
}

function shownGroups(items: readonly SidebarItem[], groups: GroupsByEnv): Map<string, Shown> {
  const index = memberIndex(groups);
  const shown = new Map<string, Shown>();

  for (const item of items) {
    const found =
      item.kind === "row" ? index.get(chatKey(item.row.envKey, item.row.id)) : undefined;

    if (item.kind === "row" && found) {
      const key = groupFoldKey(found.group.group_id);
      const entry = shown.get(key) ?? { ...found, rows: [] };

      shown.set(key, { ...entry, rows: [...entry.rows, item] });
    }
  }

  for (const [key, entry] of shown) {
    if (entry.rows.length < 2) {
      shown.delete(key);
    }
  }

  return shown;
}

function memberOrder(group: ChatGroupView, row: RowItem): number {
  return group.members.find((member) => member.conversation_id === row.row.id)?.position ?? 0;
}

function groupItems(entry: Shown, open: boolean): SidebarItem[] {
  const first = entry.rows[0];
  const head: SidebarItem = {
    kind: "group",
    key: `group:${entry.envKey}:${entry.group.group_id}`,
    envKey: entry.envKey,
    group: entry.group,
    count: entry.rows.length,
    running: entry.rows.filter((row) => row.row.status === "running").length,
    needsYou: entry.rows.some((row) => row.row.attention !== null),
    open,
    nested: first?.nested ?? false,
  };
  const rows = entry.rows
    .toSorted((left, right) => memberOrder(entry.group, left) - memberOrder(entry.group, right))
    .map((row): SidebarItem => ({ ...row, inGroup: true }));

  return open ? [head, ...rows] : [head];
}

export function foldGroupItems(
  items: readonly SidebarItem[],
  groups: GroupsByEnv,
  openFolds: ReadonlySet<string>,
): SidebarItem[] {
  const shown = shownGroups(items, groups);
  const placed = new Set<string>();

  return items.flatMap((item): SidebarItem[] => {
    const found = item.kind === "row" ? memberOf(shown, item) : undefined;

    if (item.kind !== "row" || found === undefined) {
      return [item];
    }

    const key = groupFoldKey(found.group.group_id);

    if (placed.has(key)) {
      return [];
    }

    placed.add(key);

    return groupItems(found, openFolds.has(key));
  });
}

function memberOf(shown: ReadonlyMap<string, Shown>, item: RowItem): Shown | undefined {
  return [...shown.values()].find((entry) => entry.rows.includes(item));
}

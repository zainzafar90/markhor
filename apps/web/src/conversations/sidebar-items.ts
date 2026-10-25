import type { ChatRow, ProjectGroup, SidebarGroups, Unreachable } from "./sidebar-groups.ts";

export type SidebarFolds = {
  collapsed: ReadonlySet<string>;
  settledOpen: ReadonlySet<string>;
};

export const CHATS_SECTION = "chats";
export const ELSEWHERE_SECTION = "elsewhere";

/* one entry per line the sidebar draws */
export type SidebarItem =
  | { kind: "heading"; section: "projects" | "chats"; key: string; count: number }
  | { kind: "project"; key: string; group: ProjectGroup; collapsed: boolean }
  | { kind: "row"; key: string; row: ChatRow; nested: boolean }
  | { kind: "settled"; key: string; section: string; count: number; open: boolean }
  | { kind: "more-projects"; key: string; hidden: number; canLoad: boolean }
  | { kind: "unreachable"; key: string; env: Unreachable }
  | { kind: "elsewhere"; key: string; count: number; collapsed: boolean };

function rowItems(rows: readonly ChatRow[], nested: boolean): SidebarItem[] {
  return rows.map((row) => ({ kind: "row", key: `row:${row.id}`, row, nested }));
}

function sectionRows(
  section: string,
  parts: { active: readonly ChatRow[]; settled: readonly ChatRow[] },
  folds: SidebarFolds,
  nested: boolean,
): SidebarItem[] {
  const open = folds.settledOpen.has(section);
  const items = rowItems(parts.active, nested);

  if (parts.settled.length > 0) {
    items.push({
      kind: "settled",
      key: `settled:${section}`,
      section,
      count: parts.settled.length,
      open,
    });
  }

  return open ? [...items, ...rowItems(parts.settled, nested)] : items;
}

function projectItems(groups: SidebarGroups, folds: SidebarFolds): SidebarItem[] {
  return groups.projects.flatMap((group): SidebarItem[] => {
    const collapsed = folds.collapsed.has(group.key);
    const head: SidebarItem = { kind: "project", key: `project:${group.key}`, group, collapsed };

    return collapsed ? [head] : [head, ...sectionRows(group.key, group, folds, true)];
  });
}

function tailItems(groups: SidebarGroups, folds: SidebarFolds): SidebarItem[] {
  const items: SidebarItem[] = groups.unreachable.map((env) => ({
    kind: "unreachable",
    key: `unreachable:${env.key}`,
    env,
  }));

  if (groups.hiddenProjects > 0 || groups.moreProjects) {
    items.push({
      kind: "more-projects",
      key: "more-projects",
      hidden: groups.hiddenProjects,
      canLoad: groups.moreProjects,
    });
  }

  if (groups.elsewhere.length > 0) {
    const collapsed = folds.collapsed.has(ELSEWHERE_SECTION);

    items.push({
      kind: "elsewhere",
      key: "elsewhere",
      count: groups.elsewhere.length,
      collapsed,
    });
    items.push(...(collapsed ? [] : rowItems(groups.elsewhere, true)));
  }

  return items;
}

export function sidebarItems(groups: SidebarGroups, folds: SidebarFolds): SidebarItem[] {
  return [
    {
      kind: "heading",
      section: "projects",
      key: "heading:projects",
      count: groups.projects.length,
    },
    ...projectItems(groups, folds),
    ...tailItems(groups, folds),
    {
      kind: "heading",
      section: "chats",
      key: "heading:chats",
      count: groups.chats.active.length + groups.chats.settled.length,
    },
    ...sectionRows(CHATS_SECTION, groups.chats, folds, false),
  ];
}

/* the order ⌘1–9 and ⌘↑/↓ walk */
export function itemChatIds(items: readonly SidebarItem[]): string[] {
  return items.flatMap((item) => (item.kind === "row" ? [item.row.id] : []));
}

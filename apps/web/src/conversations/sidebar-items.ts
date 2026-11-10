import type { ChatGroupView } from "../contract/conversation/chat-group-contract.ts";
import type { ChatRow } from "./sidebar-chat-rows.ts";
import type { ProjectGroup, SectionRows, SidebarGroups, Unreachable } from "./sidebar-groups.ts";

export type SidebarFolds = {
  collapsed: ReadonlySet<string>;
  settledOpen: ReadonlySet<string>;
};

const CHATS_SECTION = "chats";
const PINNED_SECTION = "pinned";
const ELSEWHERE_SECTION = "elsewhere";

export type HeadingSection = "pinned" | "projects" | "chats" | "needs-you" | "running" | "idle";

export type AgentChild = { parentTitle: string | null; under: boolean };

export type FoldKind = "settled" | "snoozed";

/* one entry per line the sidebar draws */
export type SidebarItem =
  | { kind: "heading"; section: HeadingSection; key: string; count: number }
  | {
      kind: "project";
      key: string;
      group: ProjectGroup;
      collapsed: boolean;
      /* neighbour project keys; null at an end */
      move: { up: string | null; down: string | null };
    }
  | {
      kind: "row";
      key: string;
      row: ChatRow;
      nested: boolean;
      inGroup?: true;
      /* parentTitle null: parent not listed */
      agentChild?: AgentChild;
    }
  | {
      kind: "group";
      key: string;
      envKey: string;
      group: ChatGroupView;
      count: number;
      running: number;
      needsYou: boolean;
      open: boolean;
      nested: boolean;
    }
  | { kind: FoldKind; key: string; section: string; count: number; open: boolean }
  | { kind: "more-projects"; key: string; hidden: number; canLoad: boolean }
  | { kind: "unreachable"; key: string; env: Unreachable }
  | { kind: "elsewhere"; key: string; count: number; collapsed: boolean };

export function chatRowKey(envKey: string, conversationId: string): string {
  return `${envKey}\n${conversationId}`;
}

/* snoozed folds share the settled fold store */
export function foldKey(kind: FoldKind, section: string): string {
  return kind === "settled" ? section : `snoozed:${section}`;
}

function rowItems(rows: readonly ChatRow[], nested: boolean): SidebarItem[] {
  return rows.map((row) => ({ kind: "row", key: `row:${row.envKey}:${row.id}`, row, nested }));
}

function foldItems(
  kind: FoldKind,
  section: string,
  rows: readonly ChatRow[],
  folds: SidebarFolds,
  nested: boolean,
): SidebarItem[] {
  if (rows.length === 0) {
    return [];
  }

  const open = folds.settledOpen.has(foldKey(kind, section));
  const head: SidebarItem = { kind, key: `${kind}:${section}`, section, count: rows.length, open };

  return open ? [head, ...rowItems(rows, nested)] : [head];
}

export function sectionRows(
  section: string,
  parts: SectionRows,
  folds: SidebarFolds,
  nested: boolean,
): SidebarItem[] {
  return [
    ...rowItems(parts.active, nested),
    ...foldItems("settled", section, parts.settled, folds, nested),
    ...foldItems("snoozed", section, parts.snoozed, folds, nested),
  ];
}

function projectItems(groups: SidebarGroups, folds: SidebarFolds): SidebarItem[] {
  const { projects } = groups;

  return projects.flatMap((group, index): SidebarItem[] => {
    const collapsed = folds.collapsed.has(group.key);
    const move = { up: projects[index - 1]?.key ?? null, down: projects[index + 1]?.key ?? null };
    const head: SidebarItem = {
      kind: "project",
      key: `project:${group.key}`,
      group,
      collapsed,
      move,
    };

    return collapsed ? [head] : [head, ...sectionRows(group.key, group, folds, true)];
  });
}

export function pinnedItems(groups: SidebarGroups, folds: SidebarFolds): SidebarItem[] {
  const count = groups.pinned.active.length + groups.pinned.snoozed.length;

  if (count === 0) {
    return [];
  }

  return [
    { kind: "heading", section: "pinned", key: "heading:pinned", count },
    ...sectionRows(PINNED_SECTION, groups.pinned, folds, false),
  ];
}

export function tailItems(groups: SidebarGroups, folds: SidebarFolds): SidebarItem[] {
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

  const { active, snoozed } = groups.elsewhere;
  const count = active.length + snoozed.length;

  if (count > 0) {
    const collapsed = folds.collapsed.has(ELSEWHERE_SECTION);

    items.push({ kind: "elsewhere", key: "elsewhere", count, collapsed });

    if (!collapsed) {
      items.push(
        ...rowItems(active, true),
        ...foldItems("snoozed", ELSEWHERE_SECTION, snoozed, folds, true),
      );
    }
  }

  return items;
}

function sectionCount(parts: SectionRows): number {
  return parts.active.length + parts.settled.length + parts.snoozed.length;
}

export function sidebarItems(groups: SidebarGroups, folds: SidebarFolds): SidebarItem[] {
  return [
    ...pinnedItems(groups, folds),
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
      count: sectionCount(groups.chats),
    },
    ...sectionRows(CHATS_SECTION, groups.chats, folds, false),
  ];
}

/* the order ⌘1–9 and ⌘↑/↓ walk */
export function itemChatIds(items: readonly SidebarItem[]): string[] {
  return items.flatMap((item) => (item.kind === "row" ? [item.row.id] : []));
}

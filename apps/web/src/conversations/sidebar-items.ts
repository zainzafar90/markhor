import type { ChatGroupView } from "../contract/conversation/chat-group-contract.ts";
import type { ChatRow } from "./sidebar-chat-rows.ts";
import type { ProjectGroup, SectionRows, SidebarGroups, Unreachable } from "./sidebar-groups.ts";
import type { UserSection } from "../sidebar/sidebar-sections.ts";
import { foldItems, rowItems, sectionRows } from "./sections/sidebar-row-items.ts";
import { projectItems } from "./sections/sidebar-project-items.ts";

export { foldKey, sectionRows } from "./sections/sidebar-row-items.ts";

export type SidebarFolds = {
  collapsed: ReadonlySet<string>;
  shelvedOpen: ReadonlySet<string>;
};

const CHATS_SECTION = "chats";
const PINNED_SECTION = "pinned";
const ELSEWHERE_SECTION = "elsewhere";

export type HeadingSection =
  | "pinned"
  | "projects"
  | "chats"
  | "needs-you"
  | "running"
  | "idle"
  | "working";

export type AgentChild = { parentTitle: string | null; under: boolean };

export type FoldKind = "shelved" | "snoozed";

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
      kind: "section";
      key: string;
      section: UserSection;
      count: number;
      collapsed: boolean;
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
  return parts.active.length + parts.shelved.length + parts.snoozed.length;
}

export function sidebarItems(
  groups: SidebarGroups,
  folds: SidebarFolds,
  sections: readonly UserSection[] = [],
): SidebarItem[] {
  return [
    ...pinnedItems(groups, folds),
    {
      kind: "heading",
      section: "projects",
      key: "heading:projects",
      count: groups.projects.length,
    },
    ...projectItems(groups, folds, sections),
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

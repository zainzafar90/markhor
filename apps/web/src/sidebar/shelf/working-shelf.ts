import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import type { SectionRows, SidebarGroups } from "../../conversations/sidebar-groups.ts";
import {
  pinnedItems,
  type SidebarFolds,
  type SidebarItem,
} from "../../conversations/sidebar-items.ts";
import { rowItems } from "../../conversations/sections/sidebar-row-items.ts";
import { createEnumSetting } from "../../feel/feel-enum-setting.ts";
import type { RowCompare } from "../sidebar-sort.ts";
import { statusOf } from "../sidebar-regroup.ts";

export const workingShelfSetting = createEnumSetting(
  "markhor.sidebar.working-shelf",
  ["off", "on"] as const,
  "off",
);

const isWorking = (row: ChatRow): boolean => statusOf(row) === "running";

function without(parts: SectionRows): SectionRows {
  return { ...parts, active: parts.active.filter((row) => !isWorking(row)) };
}

const running = (parts: Pick<SectionRows, "active">): ChatRow[] => parts.active.filter(isWorking);

export function shelveWorking(groups: SidebarGroups): {
  groups: SidebarGroups;
  working: ChatRow[];
} {
  return {
    working: [
      ...groups.projects.flatMap(running),
      ...running(groups.chats),
      ...running(groups.elsewhere),
    ],
    groups: {
      ...groups,
      projects: groups.projects.map((group) => ({ ...group, ...without(group) })),
      chats: without(groups.chats),
      elsewhere: {
        ...groups.elsewhere,
        active: groups.elsewhere.active.filter((row) => !isWorking(row)),
      },
    },
  };
}

/* the shelf sits right under pinned chats */
export function withWorkingShelf(
  groups: SidebarGroups,
  folds: SidebarFolds,
  compare: RowCompare,
  build: (view: SidebarGroups) => SidebarItem[],
): SidebarItem[] {
  const shelved = shelveWorking(groups);
  const items = build(shelved.groups);

  if (shelved.working.length === 0) {
    return items;
  }

  const at = pinnedItems(shelved.groups, folds).length;
  const rows = shelved.working.toSorted(compare);
  const shelf: SidebarItem[] = [
    { kind: "heading", section: "working", key: "heading:working", count: rows.length },
    ...rowItems(rows, false),
  ];

  return [...items.slice(0, at), ...shelf, ...items.slice(at)];
}

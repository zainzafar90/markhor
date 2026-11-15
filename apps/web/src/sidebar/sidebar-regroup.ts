import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import { split, type SectionRows, type SidebarGroups } from "../conversations/sidebar-groups.ts";
import {
  pinnedItems,
  sectionRows,
  tailItems,
  type HeadingSection,
  type SidebarFolds,
  type SidebarItem,
} from "../conversations/sidebar-items.ts";
import type { ShelveRule } from "./shelve/shelve-rule.ts";
import type { RowCompare } from "./sidebar-sort.ts";
import type { ChatGrouping } from "./sidebar-view-settings.ts";

type StatusSection = Extract<HeadingSection, "needs-you" | "running" | "idle">;

const STATUS_ORDER: readonly StatusSection[] = ["needs-you", "running", "idle"];

export function statusOf(row: ChatRow): StatusSection {
  if (row.attention !== null || row.status === "needs_attention") {
    return "needs-you";
  }

  return row.status === "running" || row.status === "queued" ? "running" : "idle";
}

/* every unpinned chat, whatever project it sits in */
export function allChatRows(groups: SidebarGroups): ChatRow[] {
  const parts: Partial<SectionRows>[] = [...groups.projects, groups.chats, groups.elsewhere];

  return parts.flatMap((part) => [
    ...(part.active ?? []),
    ...(part.shelved ?? []),
    ...(part.snoozed ?? []),
  ]);
}

function heading(section: HeadingSection, count: number): SidebarItem {
  return { kind: "heading", section, key: `heading:${section}`, count };
}

function statusItems(parts: SectionRows, folds: SidebarFolds): SidebarItem[] {
  const buckets = Map.groupBy(parts.active, statusOf);
  const shown = STATUS_ORDER.flatMap((section) => {
    const rows = buckets.get(section) ?? [];

    return rows.length === 0
      ? []
      : [
          heading(section, rows.length),
          ...sectionRows(section, { active: rows, shelved: [], snoozed: [] }, folds, false),
        ];
  });
  const folded = sectionRows(
    "chats",
    { active: [], shelved: parts.shelved, snoozed: parts.snoozed },
    folds,
    false,
  );
  const empty = shown.length === 0 && folded.length === 0;

  /* the chats heading carries the load note */
  return empty ? [heading("chats", 0)] : [...shown, ...folded];
}

function flatItems(parts: SectionRows, folds: SidebarFolds): SidebarItem[] {
  const count = parts.active.length + parts.shelved.length + parts.snoozed.length;

  return [heading("chats", count), ...sectionRows("chats", parts, folds, false)];
}

/* projects dissolve into one list */
export function regroupedItems(
  groups: SidebarGroups,
  folds: SidebarFolds,
  grouping: Exclude<ChatGrouping, "project">,
  now: number,
  compare: RowCompare,
  rule: ShelveRule,
): SidebarItem[] {
  const parts = split(allChatRows(groups), now, compare, rule);
  const tail = tailItems({ ...groups, elsewhere: { active: [], snoozed: [] } }, folds);

  return [
    ...pinnedItems(groups, folds),
    ...tail,
    ...(grouping === "status" ? statusItems(parts, folds) : flatItems(parts, folds)),
  ];
}

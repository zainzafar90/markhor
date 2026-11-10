import { useSyncExternalStore } from "react";

import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { chatRowKey } from "../../conversations/sidebar-items.ts";
import type { SectionRows, SidebarGroups } from "../../conversations/sidebar-groups.ts";

export type BulkKind = "pin" | "unpin" | "archive";

export function toggledKey(held: ReadonlySet<string>, key: string): ReadonlySet<string> {
  const next = new Set(held);

  if (!next.delete(key)) {
    next.add(key);
  }

  return next;
}

const sectionRows = (section: SectionRows): ChatRow[] => [
  ...section.active,
  ...section.settled,
  ...section.snoozed,
];

/* every row, folded and limit-hidden groups included */
export function allGroupRows(groups: SidebarGroups): ChatRow[] {
  return [
    ...sectionRows(groups.pinned),
    ...groups.projects.flatMap(sectionRows),
    ...sectionRows(groups.chats),
    ...groups.hiddenRows,
    ...groups.elsewhere.active,
    ...groups.elsewhere.snoozed,
  ];
}

export function heldRows(rows: readonly ChatRow[], held: ReadonlySet<string>): ChatRow[] {
  return rows.filter((row) => held.has(chatRowKey(row.envKey, row.id)));
}

/* missing: held keys with no loaded row */
export function selectionCount(
  rows: readonly ChatRow[],
  held: ReadonlySet<string>,
): { found: number; missing: number } {
  return { found: rows.length, missing: Math.max(0, held.size - rows.length) };
}

export function bulkTargets(rows: readonly ChatRow[], kind: BulkKind): ChatRow[] {
  return rows.filter((row) => {
    if (!row.known) {
      return false;
    }

    return kind === "archive" || row.pinned === (kind === "unpin");
  });
}

let held: ReadonlySet<string> = new Set();
const listeners = new Set<() => void>();

function replace(next: ReadonlySet<string>): void {
  held = next;
  listeners.forEach((listener) => listener());
}

export const chatSelection = {
  get: (): ReadonlySet<string> => held,
  toggle: (key: string): void => replace(toggledKey(held, key)),
  /* drops these keys, e.g. after they were archived */
  drop: (keys: readonly string[]): void =>
    replace(new Set([...held].filter((key) => !keys.includes(key)))),
  clear: (): void => replace(new Set()),
  subscribe(listener: () => void): () => void {
    listeners.add(listener);

    return () => void listeners.delete(listener);
  },
};

export function useChatSelection(): ReadonlySet<string> {
  return useSyncExternalStore(chatSelection.subscribe, chatSelection.get);
}

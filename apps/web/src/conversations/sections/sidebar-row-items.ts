import type { ChatRow } from "../sidebar-chat-rows.ts";
import type { SectionRows } from "../sidebar-groups.ts";
import type { FoldKind, SidebarFolds, SidebarItem } from "../sidebar-items.ts";

/* snoozed folds share the settled fold store */
export function foldKey(kind: FoldKind, section: string): string {
  return kind === "settled" ? section : `snoozed:${section}`;
}

export function rowItems(rows: readonly ChatRow[], nested: boolean): SidebarItem[] {
  return rows.map((row) => ({ kind: "row", key: `row:${row.envKey}:${row.id}`, row, nested }));
}

export function foldItems(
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

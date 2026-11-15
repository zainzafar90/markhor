import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import type { SidebarItem } from "../../conversations/sidebar-items.ts";
import { rowCompare } from "../../sidebar/sidebar-sort.ts";
import type { ChatSort } from "../../sidebar/sidebar-view-settings.ts";
import { slotKey } from "../state/deck-model.ts";

export function shelfItems(rows: readonly ChatRow[], sort: ChatSort): SidebarItem[] {
  return rows
    .toSorted(rowCompare(sort))
    .map((row) => ({ kind: "row", key: slotKey(row), row, nested: false }));
}

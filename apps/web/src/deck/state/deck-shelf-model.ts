import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import type { SidebarItem } from "../../conversations/sidebar-items.ts";
import { slotKey } from "./deck-model.ts";

export function shelfItems(rows: readonly ChatRow[]): SidebarItem[] {
  return rows.map((row) => ({ kind: "row", key: slotKey(row), row, nested: false }));
}

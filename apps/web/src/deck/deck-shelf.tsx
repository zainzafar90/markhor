import type { ReactElement } from "react";

import { ConversationList } from "../conversations/conversation-list.tsx";
import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import type { SidebarItem } from "../conversations/sidebar-items.ts";
import { slotKey } from "./deck-model.ts";

/* the existing row, so rename, pin and unsnooze keep working */
export function DeckShelf(props: { rows: readonly ChatRow[] }): ReactElement {
  if (props.rows.length === 0) {
    return <p className="sidebar-note">The shelf is empty.</p>;
  }

  const items: SidebarItem[] = props.rows.map((row) => ({
    kind: "row",
    key: slotKey(row),
    row,
    nested: false,
  }));

  return <ConversationList items={items} load={{ kind: "ready" }} />;
}

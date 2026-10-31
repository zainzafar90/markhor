import type { ReactElement } from "react";

import { ConversationList } from "../../conversations/conversation-list.tsx";
import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { shelfItems } from "./deck-shelf-model.ts";

/* the existing row, so rename, pin and unsnooze keep working */
export function DeckShelf(props: { rows: readonly ChatRow[] }): ReactElement {
  if (props.rows.length === 0) {
    return <p className="sidebar-note">The shelf is empty.</p>;
  }

  const items = shelfItems(props.rows);

  return <ConversationList items={items} load={{ kind: "ready" }} />;
}

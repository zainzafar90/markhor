import type { ReactElement } from "react";

import { ConversationList } from "../../conversations/conversation-list.tsx";
import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { chatSortSetting } from "../../sidebar/sidebar-view-settings.ts";
import { shelfItems } from "./deck-shelf-model.ts";

/* reuses existing row so rename/pin/unsnooze work */
export function DeckShelf(props: { rows: readonly ChatRow[] }): ReactElement {
  const sort = chatSortSetting.use();

  if (props.rows.length === 0) {
    return <p className="sidebar-note">The shelf is empty.</p>;
  }

  const items = shelfItems(props.rows, sort);

  return <ConversationList items={items} load={{ kind: "ready" }} />;
}

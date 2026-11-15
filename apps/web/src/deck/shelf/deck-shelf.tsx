import { useMemo, type ReactElement } from "react";

import { ConversationList } from "../../conversations/conversation-list.tsx";
import {
  SidebarActionsContext,
  useSidebarActions,
  type SidebarActions,
} from "../../conversations/sidebar-actions.ts";
import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { chatSortSetting } from "../../sidebar/sidebar-view-settings.ts";
import { shelfItems } from "./deck-shelf-model.ts";

const NO_MOVES: SidebarActions["chatMoves"] = new Map();

/* reuses existing row so rename/pin/unsnooze work */
export function DeckShelf(props: { rows: readonly ChatRow[] }): ReactElement {
  const sort = chatSortSetting.use();
  const actions = useSidebarActions();
  /* shelf is sorted, never hand-ordered */
  const sorted = useMemo(() => ({ ...actions, chatMoves: NO_MOVES }), [actions]);

  if (props.rows.length === 0) {
    return <p className="sidebar-note">The shelf is empty.</p>;
  }

  const items = shelfItems(props.rows, sort);

  return (
    <SidebarActionsContext.Provider value={sorted}>
      <ConversationList items={items} load={{ kind: "ready" }} />
    </SidebarActionsContext.Provider>
  );
}

import { useMemo, type ReactElement } from "react";

import { ConversationList } from "../../conversations/conversation-list.tsx";
import {
  SidebarActionsContext,
  useSidebarActions,
  type SidebarActions,
} from "../../conversations/sidebar-actions.ts";
import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { chatSortSetting } from "../../sidebar/sidebar-view-settings.ts";
import { slotKey } from "../state/deck-model.ts";
import { shelfItems } from "./deck-shelf-model.ts";

const NO_MOVES: SidebarActions["chatMoves"] = new Map();

/* reuses existing row so rename/pin/unsnooze work */
export function DeckShelf(props: {
  rows: readonly ChatRow[];
  /* shelved for room; these lead */
  full: readonly ChatRow[];
}): ReactElement {
  const sort = chatSortSetting.use();
  const actions = useSidebarActions();
  /* shelf is sorted, never hand-ordered */
  const sorted = useMemo(() => ({ ...actions, chatMoves: NO_MOVES }), [actions]);

  if (props.rows.length === 0) {
    return <p className="sidebar-note">The shelf is empty.</p>;
  }

  const fullKeys = new Set(props.full.map(slotKey));
  const idle = props.rows.filter((row) => !fullKeys.has(slotKey(row)));

  return (
    <SidebarActionsContext.Provider value={sorted}>
      {props.full.length > 0 && (
        <div className="deck-shelf-full">
          <p className="sidebar-note">Deck full: moved to make room, not for being idle.</p>
          <ConversationList items={shelfItems(props.full, sort)} load={{ kind: "ready" }} />
        </div>
      )}
      {idle.length > 0 && (
        <ConversationList items={shelfItems(idle, sort)} load={{ kind: "ready" }} />
      )}
    </SidebarActionsContext.Provider>
  );
}

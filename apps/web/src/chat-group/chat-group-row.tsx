import type { ReactElement } from "react";

import { CaretIcon } from "../art/icon.tsx";
import { useSidebarActions } from "../conversations/sidebar-actions.ts";
import type { SidebarItem } from "../conversations/sidebar-items.ts";
import { groupFoldKey } from "./chat-group-sidebar-items.ts";
import "../styles/chat-group-sidebar.css";

type GroupItem = Extract<SidebarItem, { kind: "group" }>;

function statusNote(item: GroupItem): string | null {
  if (item.needsYou) {
    return "needs you";
  }

  return item.running > 0 ? `${item.running} running` : null;
}

export function ChatGroupRow(props: { item: GroupItem }): ReactElement {
  const actions = useSidebarActions();
  const { item } = props;
  const foldKey = groupFoldKey(item.group.group_id);
  const note = statusNote(item);

  return (
    <div className={item.nested ? "chat-group nested" : "chat-group"}>
      <button
        type="button"
        className="chat-group-fold"
        aria-expanded={item.open}
        aria-label={`${item.open ? "Fold" : "Unfold"} the ${item.count} compared chats`}
        onClick={() => actions.setSettledOpen(foldKey, !item.open)}
      >
        <CaretIcon />
      </button>
      <button
        type="button"
        className="chat-group-main"
        title="Open the comparison"
        onClick={() =>
          actions.openView({
            kind: "compare",
            envKey: item.envKey,
            groupId: item.group.group_id,
          })
        }
      >
        <span className="chat-group-line">
          <span className="chat-group-name">
            Compare · <span className="tabular">{item.count}</span>
          </span>
          {note !== null && <span className="badge badge-amber">{note}</span>}
        </span>
        <span className="chat-group-title">{item.group.title}</span>
      </button>
    </div>
  );
}

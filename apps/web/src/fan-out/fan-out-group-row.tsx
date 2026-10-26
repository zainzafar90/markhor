import type { ReactElement } from "react";

import { CaretIcon } from "../art/icon.tsx";
import { useSidebarActions } from "../conversations/sidebar-actions.ts";
import type { SidebarItem } from "../conversations/sidebar-items.ts";
import { groupFoldKey } from "./fan-out-sidebar-items.ts";
import "../styles/fan-out-sidebar.css";

type GroupItem = Extract<SidebarItem, { kind: "group" }>;

function statusNote(item: GroupItem): string | null {
  if (item.needsYou) {
    return "needs you";
  }

  return item.running > 0 ? `${item.running} running` : null;
}

export function FanOutGroupRow(props: { item: GroupItem }): ReactElement {
  const actions = useSidebarActions();
  const { item } = props;
  const foldKey = groupFoldKey(item.group.group_id);
  const note = statusNote(item);

  return (
    <div className={item.nested ? "fan-out-group nested" : "fan-out-group"}>
      <button
        type="button"
        className="fan-out-group-fold"
        aria-expanded={item.open}
        aria-label={`${item.open ? "Fold" : "Unfold"} the ${item.count} compared chats`}
        onClick={() => actions.setSettledOpen(foldKey, !item.open)}
      >
        <CaretIcon />
      </button>
      <button
        type="button"
        className="fan-out-group-main"
        title="Open the comparison"
        onClick={() =>
          actions.openView({
            kind: "compare",
            envKey: item.envKey,
            groupId: item.group.group_id,
          })
        }
      >
        <span className="fan-out-group-line">
          <span className="fan-out-group-name">
            Compare · <span className="tabular">{item.count}</span>
          </span>
          {note !== null && <span className="badge badge-amber">{note}</span>}
        </span>
        <span className="fan-out-group-title">{item.group.title}</span>
      </button>
    </div>
  );
}

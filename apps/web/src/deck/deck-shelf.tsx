import type { ReactElement } from "react";

import { ChatRowLine } from "../conversations/chat-row-line.tsx";
import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";

/* the existing row, so rename, pin and unsnooze keep working */
export function DeckShelf(props: { rows: readonly ChatRow[] }): ReactElement {
  if (props.rows.length === 0) {
    return <p className="sidebar-note">The shelf is empty.</p>;
  }

  return (
    <ul className="conversation-list deck-shelf">
      {props.rows.map((row) => (
        <li key={`${row.envKey}:${row.id}`} className="conversation-item">
          <ChatRowLine row={row} nested={false} />
        </li>
      ))}
    </ul>
  );
}

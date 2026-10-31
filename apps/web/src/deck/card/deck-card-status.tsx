import type { ReactElement } from "react";

import type { TodoItem } from "../../contract/run/todo-contract.ts";
import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import type { ChatStatus } from "../../status/chat-status.ts";
import { DeckChanges, useDeckChanges } from "../deck-changes.tsx";
import { DeckFailReason } from "./deck-fail-reason.tsx";
import { DeckStepsBar } from "./deck-steps-bar.tsx";

/* plan, changes or failure reason: the meta line's tail */
export function DeckStatusExtras(props: {
  row: ChatRow;
  status: ChatStatus;
  items: readonly TodoItem[];
}): ReactElement {
  const { row, status } = props;
  const changes = useDeckChanges(row.id, status === "done");

  if (status === "failed" && row.failReason !== undefined) {
    return <DeckFailReason reason={row.failReason} />;
  }

  return changes === null ? <DeckStepsBar items={props.items} /> : <DeckChanges totals={changes} />;
}

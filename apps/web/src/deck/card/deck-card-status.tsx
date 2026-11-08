import type { ReactElement } from "react";

import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import type { ChatStatus } from "../../status/chat-status.ts";
import { TodoUnavailable } from "../../todo/todo-unavailable.tsx";
import type { TodoLoad } from "../../todo/use-todo-list.ts";
import { DeckChanges, useDeckChanges } from "../deck-changes.tsx";
import { DeckFailReason } from "./deck-fail-reason.tsx";
import { DeckStepsBar } from "./deck-steps-bar.tsx";

export function DeckStatusExtras(props: {
  row: ChatRow;
  status: ChatStatus;
  plan: TodoLoad;
}): ReactElement {
  const { row, status } = props;
  const changes = useDeckChanges(row.id, status === "done");

  if (status === "failed" && row.failReason !== undefined) {
    return <DeckFailReason reason={row.failReason} />;
  }

  if (changes !== null) {
    return <DeckChanges totals={changes} />;
  }

  return props.plan.failed ? <TodoUnavailable /> : <DeckStepsBar items={props.plan.items} />;
}

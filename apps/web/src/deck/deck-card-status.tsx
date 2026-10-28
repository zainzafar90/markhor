import type { ReactElement } from "react";

import type { TodoItem } from "../contract/todo-contract.ts";
import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import { HarnessMark } from "../harness/harness-mark.tsx";
import type { ChatStatus } from "../status/chat-status.ts";
import { StatusLabel } from "../status/status-ring.tsx";
import { DeckChanges, useDeckChanges } from "./deck-changes.tsx";
import { DeckStepsBar } from "./deck-steps-bar.tsx";

/* quiet status, then the plan or what a finished chat changed */
export function DeckStatusLine(props: {
  row: ChatRow;
  status: ChatStatus;
  progress: number | null;
  items: readonly TodoItem[];
}): ReactElement {
  const { row, status } = props;
  const changes = useDeckChanges(row.id, status === "done");

  return (
    <span className="deck-line deck-status-line">
      <StatusLabel status={status} progress={props.progress} />
      {changes === null ? <DeckStepsBar items={props.items} /> : <DeckChanges totals={changes} />}
      <HarnessMark harness={row.harness} />
    </span>
  );
}

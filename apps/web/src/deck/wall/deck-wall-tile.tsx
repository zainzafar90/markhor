import type { ReactElement } from "react";

import { AppSessionContext } from "../../app/app-context.tsx";
import { relativeTime } from "../../conversations/relative-time.ts";
import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { sessionFor, useEnvironments } from "../../environments/environments-context.tsx";
import { chatStatus } from "../../status/chat-status.ts";
import { StatusLabel } from "../../status/status-ring.tsx";
import { todoSummary } from "../../todo/todo-model.ts";
import { TodoUnavailable } from "../../todo/todo-unavailable.tsx";
import { useTodoLoad } from "../../todo/use-todo-list.ts";
import { CommitAndPush } from "../away/away-row-actions.tsx";
import { changeLine } from "../away/away-summary-model.ts";
import { Decision } from "../card/deck-card-ask.tsx";
import { ReplyField } from "../peek/deck-peek-body.tsx";
import { DeckProjectIcon } from "../card/deck-project-icon.tsx";
import { DeckStepsBar } from "../card/deck-steps-bar.tsx";
import type { PeekView } from "../peek/use-deck-peek-data.ts";
import { wallAgentLine } from "./deck-wall-model.ts";
import { usePeekData } from "../peek/use-deck-peek-data.ts";
import "../card/deck-card.css";
import "../peek/deck-peek.css";

type WallTileProps = {
  row: ChatRow;
  selected: boolean;
  now: number;
  onSelect(): void;
  onOpen(): void;
};

function Decisions(props: {
  row: ChatRow;
  data: PeekView | undefined;
  onOpen(): void;
}): ReactElement | null {
  const { row } = props;
  const { data } = props;
  const status = chatStatus(row);
  const ask = data?.ask ?? null;

  if (status === "needs_you" && ask !== null) {
    return (
      <div className="wall-tile-ask">
        <p className="wall-tile-question">{ask.summary}</p>
        <div className="wall-tile-actions">
          {ask.kind === "approval" ? (
            <Decision row={row} approvalId={ask.approvalId} disabled={!data?.decidable} />
          ) : (
            <button type="button" className="deck-ask-button" onClick={props.onOpen}>
              Answer
            </button>
          )}
        </div>
      </div>
    );
  }

  if (status === "done") {
    return (
      <div className="wall-tile-actions">
        <CommitAndPush row={row} />
      </div>
    );
  }

  if (status === "failed") {
    return (
      <div className="wall-tile-actions">
        <p className="wall-tile-reason">
          {row.failReason ?? changeLine(data?.exchange.agent ?? null) ?? "Failed"}
        </p>
        <button type="button" className="deck-ask-button" onClick={props.onOpen}>
          Open
        </button>
      </div>
    );
  }

  return null;
}

function TileBody(props: WallTileProps): ReactElement {
  const { row, now } = props;
  const plan = useTodoLoad(row.id);
  const items = plan.items;
  const summary = todoSummary(items);
  const { data, error } = usePeekData(row);
  const last = wallAgentLine(data, error);
  const time = row.lastActivityAt === null ? null : relativeTime(row.lastActivityAt, now);

  return (
    <li
      className="wall-tile"
      data-selected={props.selected ? "true" : undefined}
      data-status={chatStatus(row)}
      tabIndex={props.selected ? 0 : -1}
      onClick={props.onSelect}
      onFocus={props.onSelect}
    >
      <header className="wall-tile-head">
        <DeckProjectIcon projectId={row.projectId} name={row.projectName} />
        <h2 className="wall-tile-title">{row.title}</h2>
        {time !== null && <time className="deck-time tabular">{time}</time>}
      </header>
      <div className="wall-tile-status">
        <StatusLabel
          status={chatStatus(row)}
          progress={summary.total === 0 ? null : summary.done / summary.total}
        />
        {plan.failed ? <TodoUnavailable /> : <DeckStepsBar items={items} />}
      </div>
      <p className="wall-tile-last">{last}</p>
      <Decisions data={data} row={row} onOpen={props.onOpen} />
      {props.selected && <ReplyField conversationId={row.id} />}
    </li>
  );
}

export function WallTile(props: WallTileProps): ReactElement | null {
  const environments = useEnvironments();
  const session = sessionFor(environments, props.row.envKey);

  if (session === null) {
    return null;
  }

  return (
    <AppSessionContext.Provider value={session}>
      <TileBody {...props} />
    </AppSessionContext.Provider>
  );
}

export function EmptyTile(): ReactElement {
  return (
    <li className="wall-tile" data-empty="true">
      <span>Empty slot</span>
    </li>
  );
}

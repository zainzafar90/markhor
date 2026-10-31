import type { ReactElement } from "react";

import { AppSessionContext } from "../../app/app-context.tsx";
import { sessionFor, useEnvironments } from "../../environments/environments-context.tsx";
import { HARNESS_LABEL } from "../../harness/harness-choice.ts";
import { chatStatus } from "../../status/chat-status.ts";
import { StatusRing } from "../../status/status-ring.tsx";
import { todoSummary } from "../../todo/todo-model.ts";
import { useTodoList } from "../../todo/use-todo-list.ts";
import { agoLabel } from "./away-clock.ts";
import { REASON_WOKE } from "./away-reason.ts";
import { AwayRowActions } from "./away-row-actions.tsx";
import { awayRowText, type AwayItem } from "./away-summary-model.ts";
import { usePeekData } from "../peek/use-deck-peek-data.ts";

function agentOf(item: AwayItem): string | null {
  const { harness, acpAgent } = item.row;

  return harness === null ? null : (acpAgent ?? HARNESS_LABEL[harness]);
}

function Body(props: {
  item: AwayItem;
  machine: string;
  now: number;
  onOpen(): void;
}): ReactElement {
  const { item, machine, now } = props;
  const { row, entry } = item;
  const { data } = usePeekData(row);
  const summary = todoSummary(useTodoList(row.id));
  const changed = awayRowText(data?.ask ?? null, data?.exchange.agent ?? null);
  const at = row.lastActivityAt === null ? null : Date.parse(row.lastActivityAt);
  const who = [agentOf(item), machine, `woke by ${REASON_WOKE[entry.reason]}`];

  return (
    <div className="away-row" data-reason={entry.reason}>
      <StatusRing
        status={chatStatus(row)}
        progress={summary.total === 0 ? null : summary.done / summary.total}
      />
      <div className="away-row-text">
        <h3 className="away-row-title">{row.title}</h3>
        <p
          className="away-row-changed"
          data-decision={data?.ask !== null && data?.ask !== undefined}
        >
          {changed}
        </p>
        <p className="away-row-meta">
          {who.filter((part) => part !== null).join(" · ")}
          {at !== null && Number.isFinite(at) && `, ${agoLabel(at, now)}`}
        </p>
      </div>
      <AwayRowActions
        row={row}
        reason={entry.reason}
        ask={data?.ask ?? null}
        decidable={data?.decidable === true}
        onOpen={props.onOpen}
      />
    </div>
  );
}

export function AwaySummaryRow(props: {
  item: AwayItem;
  now: number;
  onOpen(): void;
}): ReactElement | null {
  const environments = useEnvironments();
  const session = sessionFor(environments, props.item.row.envKey);

  if (session === null) {
    return null;
  }

  return (
    <AppSessionContext.Provider value={session}>
      <Body
        item={props.item}
        machine={session.environment.label}
        now={props.now}
        onOpen={props.onOpen}
      />
    </AppSessionContext.Provider>
  );
}

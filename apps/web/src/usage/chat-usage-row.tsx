import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { chatUsageQuery } from "./usage-queries.ts";
import { chatUsageCell } from "./usage-summary-model.ts";

function UsageValue(props: { conversationId: string }): ReactElement {
  const query = useQuery(chatUsageQuery(useAppSession(), props.conversationId));

  if (query.data !== undefined) {
    const cell = chatUsageCell(query.data);

    return (
      <span className="tabular" title={cell.exact}>
        {cell.text}
      </span>
    );
  }

  if (query.isError) {
    return (
      <span className="panel-muted" title={query.error.message}>
        Couldn't load token use
      </span>
    );
  }

  return (
    <span className="panel-muted">{query.isPaused ? "Waits for the connection" : "Counting…"}</span>
  );
}

/* a fixed row: loading never shifts layout */
export function ChatUsageRow(props: { conversationId: string }): ReactElement {
  return (
    <div className="detail-row">
      <dt className="label">Tokens</dt>
      <dd>
        <UsageValue conversationId={props.conversationId} />
      </dd>
    </div>
  );
}

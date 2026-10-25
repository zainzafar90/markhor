import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { chatUsageView } from "./chat-usage-row-model.ts";
import { chatUsageQuery } from "./usage-queries.ts";
import { RetryButton } from "./usage-query-status.tsx";
import type { RefreshLine } from "./usage-refresh-model.ts";

function StaleLine(props: { line: RefreshLine; retry: ReactElement }): ReactElement {
  if (!props.line.failed) {
    return (
      <p className="usage-status chat-usage-status" aria-live="polite">
        {props.line.text}
      </p>
    );
  }

  return (
    <p className="usage-status usage-status-failed chat-usage-status" role="alert">
      <span>{props.line.text}</span>
      {props.retry}
    </p>
  );
}

function UsageValue(props: { conversationId: string }): ReactElement {
  const query = useQuery(chatUsageQuery(useAppSession(), props.conversationId));
  const view = chatUsageView(query);
  const retry = <RetryButton query={query} />;

  if (view.kind === "waiting") {
    return <span className="panel-muted chat-usage-value">{view.text}</span>;
  }

  if (view.kind === "failed") {
    return (
      <>
        <span className="panel-muted chat-usage-value" title={view.message} role="alert">
          Couldn't load token use
        </span>
        {retry}
      </>
    );
  }

  return (
    <>
      <span
        className="tabular chat-usage-value"
        data-stale={view.stale !== null}
        title={view.cell.exact}
      >
        {view.cell.text}
      </span>
      {view.stale !== null && <StaleLine line={view.stale} retry={retry} />}
    </>
  );
}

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

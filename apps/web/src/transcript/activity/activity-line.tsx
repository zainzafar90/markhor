import { memo, useId, type ReactElement, type ReactNode } from "react";

import "../../styles/transcript-tail.css";
import "../../styles/activity-line.css";
import { countRender } from "../../perf/render-counts.ts";
import { useActivityExpanded } from "./activity-expanded.ts";
import { ActivityPanel } from "./activity-panel.tsx";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { StatusDots } from "../waiting/status-dots.tsx";
import { StatusText } from "../waiting/status-text.tsx";
import { CaretIcon } from "../../art/icon.tsx";

/* one line; tasks join after a dot */
export const ActivityLine = memo(function ActivityLine(props: {
  store: TranscriptStore;
  runId: string | null;
  turnId: string;
  queued?: boolean;
  startedAt: number | null;
  joined?: ReactNode;
}): ReactElement {
  const { store, runId } = props;

  countRender("activity-line");

  const [expanded, toggle] = useActivityExpanded(store.conversationId);
  const panelId = useId();

  return (
    <div className="transcript-tail activity-line">
      <span className="visually-hidden" role="status">
        {props.queued ? "Queued" : "Waiting for the agent"}
      </span>
      <div className="activity-row">
        <button
          type="button"
          className="activity-toggle"
          aria-expanded={runId === null ? undefined : expanded}
          aria-controls={runId === null ? undefined : panelId}
          aria-label="Agent activity"
          data-expanded={expanded && runId !== null ? "true" : undefined}
          onClick={toggle}
          disabled={runId === null}
        >
          <StatusDots />
          {props.queued ? (
            <span className="status-text status-muted" aria-hidden="true">
              Queued
            </span>
          ) : (
            <StatusText store={store} turnId={props.turnId} startedAt={props.startedAt} />
          )}
          {runId !== null && (
            <span className="activity-caret" aria-hidden="true">
              <CaretIcon size={11} />
            </span>
          )}
        </button>
        {props.joined}
      </div>
      {expanded && runId !== null && <ActivityPanel id={panelId} store={store} runId={runId} />}
    </div>
  );
});

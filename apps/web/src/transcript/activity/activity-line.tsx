import { memo, useCallback, useId, useRef, useState, type ReactElement } from "react";

import "../../styles/transcript-tail.css";
import "../../styles/activity-line.css";
import { countRender } from "../../perf/render-counts.ts";
import { ActivityElapsed } from "./activity-elapsed.tsx";
import { useActivityExpanded } from "./activity-expanded.ts";
import type { ActivityView } from "./activity-index.ts";
import { ActivityPanel } from "./activity-panel.tsx";
import { ActivitySpinner } from "./activity-spinner.tsx";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { useActivityFeed } from "./use-activity-feed.ts";
import { CaretIcon } from "../../art/icon.tsx";

/* memo: parent renders per row resize must not reach the line */
export const ActivityLine = memo(function ActivityLine(props: {
  store: TranscriptStore;
  runId: string;
  startedAt: number | null;
}): ReactElement {
  const { store, runId } = props;

  countRender("activity-line");

  const [expanded, toggle] = useActivityExpanded(store.conversationId);
  const [first] = useState(() => store.blocks.activity(runId).label);
  const label = useRef<HTMLSpanElement>(null);
  const panelId = useId();
  const write = useCallback((view: ActivityView) => {
    if (label.current && label.current.textContent !== view.label) {
      label.current.textContent = view.label;
    }
  }, []);

  useActivityFeed(store, runId, write);

  return (
    <div className="transcript-tail activity-line" role="status" aria-live="off">
      <button
        type="button"
        className="activity-toggle"
        aria-expanded={expanded}
        aria-controls={panelId}
        data-expanded={expanded ? "true" : undefined}
        onClick={toggle}
      >
        <ActivitySpinner />
        <span className="activity-label" ref={label}>
          {first}
        </span>
        {props.startedAt !== null && <ActivityElapsed since={props.startedAt} />}
        <span className="activity-caret" aria-hidden="true">
          <CaretIcon size={11} />
        </span>
      </button>
      {expanded && <ActivityPanel id={panelId} store={store} runId={runId} />}
    </div>
  );
});

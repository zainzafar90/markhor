import { memo, useCallback, useId, useRef, useState, type ReactElement } from "react";

import "../../styles/transcript-tail.css";
import "../../styles/activity-line.css";
import { countRender } from "../../perf/render-counts.ts";
import { ActivityElapsed } from "./activity-elapsed.tsx";
import { useActivityExpanded } from "./activity-expanded.ts";
import type { ActivityView } from "./activity-index.ts";
import { ActivityPanel } from "./activity-panel.tsx";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { useActivityFeed } from "./use-activity-feed.ts";
import { AgentMark } from "../../art/agent-mark.tsx";
import { CaretIcon } from "../../art/icon.tsx";

const plain = (text: string): string => text.replaceAll("`", "");

/* memo: row resizes must not re-render line */
export const ActivityLine = memo(function ActivityLine(props: {
  store: TranscriptStore;
  runId: string;
  startedAt: number | null;
}): ReactElement {
  const { store, runId } = props;

  countRender("activity-line");

  const [expanded, toggle] = useActivityExpanded(store.conversationId);
  const [first] = useState(() => plain(store.blocks.activity(runId).label));
  const label = useRef<HTMLSpanElement>(null);
  const panelId = useId();
  const write = useCallback((view: ActivityView) => {
    const text = plain(view.label);

    if (label.current && label.current.textContent !== text) {
      label.current.textContent = text;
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
        <AgentMark state="working" />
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

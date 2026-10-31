import { memo, type ReactElement, type ReactNode } from "react";

import { countRender } from "../../perf/render-counts.ts";
import type { ActivityItem } from "./activity-items.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { useActivityView } from "./use-activity-feed.ts";
import { CheckIcon, CloseIcon } from "../../art/icon.tsx";

const MARKS: Record<ActivityItem["state"], ReactNode> = {
  running: "…",
  done: <CheckIcon size={12} />,
  failed: <CloseIcon size={12} />,
};

function Items(props: { items: readonly ActivityItem[] }): ReactElement {
  return (
    <ol className="activity-items">
      {props.items.map((item) => (
        <li key={item.id} className="activity-item" data-state={item.state}>
          <span className="activity-mark" aria-hidden="true">
            {MARKS[item.state]}
          </span>
          <span className="activity-text">{item.text}</span>
          <span className="visually-hidden">{item.state}</span>
        </li>
      ))}
    </ol>
  );
}

/* plain text only; the agent's words are never parsed */
export const ActivityPanel = memo(function ActivityPanel(props: {
  id: string;
  store: TranscriptStore;
  runId: string;
}): ReactElement {
  const view = useActivityView(props.store, props.runId);

  countRender("activity-panel");

  return (
    <div className="activity-panel" id={props.id} role="region" aria-label="Recent activity">
      <Items items={view.items} />
      {view.thought.length > 0 && (
        <div className="activity-thought">
          {view.thought.map((line, at) => (
            <p key={at} className="activity-thought-line">
              {line}
            </p>
          ))}
        </div>
      )}
    </div>
  );
});

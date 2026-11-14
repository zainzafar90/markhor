import type { ReactElement } from "react";

import type { BackgroundTaskKind } from "../contract/background/background-tasks-contract.ts";
import { ToolKindIcon } from "../transcript/tool/tool-kind-icon.tsx";
import {
  unlistedCount,
  unlistedLine,
  WAKEUP_TASK_ID,
  wakesInLabel,
  type BackgroundTasks,
} from "./background-tasks-state.ts";
import "./background-tasks.css";

const KIND_LABEL: Record<BackgroundTaskKind, string> = { command: "Command", agent: "Agent" };

export type WakeupTime = { due: number; now: number };

export function BackgroundTasksList(props: {
  background: BackgroundTasks;
  wakeup: WakeupTime | null;
}): ReactElement {
  const { background, wakeup } = props;
  const more = unlistedCount(background);

  return (
    <div className="background-list">
      <h3 className="background-heading">Running</h3>
      <ul className="background-items">
        {background.tasks.map((task) => (
          <li key={task.id} className="background-item">
            <span className="background-item-icon">
              <ToolKindIcon kind={task.kind} />
            </span>
            <span className="background-item-text">
              <span className="background-item-title" title={task.description}>
                {task.description}
              </span>
              <span className="background-item-kind">
                {task.id === WAKEUP_TASK_ID && wakeup !== null
                  ? wakesInLabel(wakeup.due, wakeup.now)
                  : KIND_LABEL[task.kind]}
              </span>
            </span>
          </li>
        ))}
      </ul>
      {more > 0 && <p className="background-more">{unlistedLine(more)}</p>}
    </div>
  );
}

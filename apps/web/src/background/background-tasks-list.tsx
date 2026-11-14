import type { ReactElement } from "react";

import type { BackgroundTaskKind } from "../contract/background/background-tasks-contract.ts";
import { ToolKindIcon } from "../transcript/tool/tool-kind-icon.tsx";
import { unlistedCount, unlistedLine, type BackgroundTasks } from "./background-tasks-state.ts";
import "./background-tasks.css";

const KIND_LABEL: Record<BackgroundTaskKind, string> = { command: "Command", agent: "Agent" };

export function BackgroundTasksList(props: { background: BackgroundTasks }): ReactElement {
  const { background } = props;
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
              <span className="background-item-kind">{KIND_LABEL[task.kind]}</span>
            </span>
          </li>
        ))}
      </ul>
      {more > 0 && <p className="background-more">{unlistedLine(more)}</p>}
    </div>
  );
}

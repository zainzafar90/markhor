import type { ReactElement } from "react";

import type { ScheduleTaskView } from "../contract/schedule/schedule-task-contract.ts";
import type { TaskStatus } from "./schedule-task-status.ts";
import type { ScheduleTaskActions } from "./use-schedule-task-actions.ts";

function toggleLabel(status: TaskStatus): string {
  if (status.kind === "agent_waiting") {
    return "Enable";
  }

  return status.kind === "paused" ? "Resume" : "Pause";
}

export function ScheduleTaskButtons(props: {
  task: ScheduleTaskView;
  status: TaskStatus;
  actions: ScheduleTaskActions;
  onEdit(): void;
  onDelete(): void;
}): ReactElement {
  const { actions, task } = props;
  const busy = actions.command.state.kind === "pending";
  const primary = props.status.kind === "agent_waiting";

  return (
    <div className="schedule-actions" role="group" aria-label={`Actions for ${task.name}`}>
      <button
        type="button"
        className={primary ? "button small primary" : "button small"}
        disabled={busy}
        onClick={() => void actions.setEnabled(!task.enabled)}
      >
        {toggleLabel(props.status)}
      </button>
      <button
        type="button"
        className="button small"
        disabled={busy}
        onClick={() => void actions.runNow()}
      >
        {busy ? "Working…" : "Run now"}
      </button>
      <button type="button" className="button small" disabled={busy} onClick={props.onEdit}>
        Edit
      </button>
      <button
        type="button"
        className="button small quiet schedule-delete"
        disabled={busy}
        onClick={props.onDelete}
      >
        Delete
      </button>
    </div>
  );
}

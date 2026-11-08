import { useQuery } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { ScheduleTaskView } from "../contract/schedule/schedule-task-contract.ts";
import { formatInstant } from "./schedule-describe.ts";
import { ScheduleCleanupButton } from "./schedule-cleanup-button.tsx";
import { ScheduleRunChip } from "./schedule-run-chip.tsx";
import { scheduleRunsQuery } from "./schedule-queries.ts";

function RunList(props: {
  session: AppSession;
  task: ScheduleTaskView;
  onOpenChat(conversationId: string): void;
  onOpenWorktrees(projectId: string): void;
}): ReactElement {
  const query = useQuery(scheduleRunsQuery(props.session, props.task.task_id));

  if (query.isPending) {
    return <p className="view-note">Loading runs…</p>;
  }

  if (query.isError) {
    return (
      <p className="form-error" role="alert">
        Runs didn't load: {query.error.message}{" "}
        <button type="button" className="button small" onClick={() => void query.refetch()}>
          Try again
        </button>
      </p>
    );
  }

  if (query.data.runs.length === 0) {
    return <p className="view-note">No runs yet.</p>;
  }

  return (
    <ul className="schedule-runs">
      {query.data.runs.map((run) => {
        const chat = run.conversation_id;

        return (
          <li key={run.run_id} className="schedule-run">
            <span className="schedule-run-time tabular">
              {formatInstant(run.due_at, props.task.time_zone)}
            </span>
            <ScheduleRunChip run={run} />
            {chat !== null && (
              <button
                type="button"
                className="button small quiet"
                onClick={() => props.onOpenChat(chat)}
              >
                Open chat
              </button>
            )}
            <ScheduleCleanupButton
              run={run}
              target={props.task.target}
              onOpenWorktrees={props.onOpenWorktrees}
            />
          </li>
        );
      })}
    </ul>
  );
}

/* the runs load only once the disclosure opens */
export function ScheduleRunHistory(props: {
  session: AppSession;
  task: ScheduleTaskView;
  onOpenChat(conversationId: string): void;
  onOpenWorktrees(projectId: string): void;
}): ReactElement {
  const [open, setOpen] = useState(false);

  return (
    <details className="schedule-history" onToggle={(event) => setOpen(event.currentTarget.open)}>
      <summary>Run history</summary>
      {open && <RunList {...props} />}
    </details>
  );
}

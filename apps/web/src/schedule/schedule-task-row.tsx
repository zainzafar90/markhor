import { useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { ScheduleTaskView } from "../contract/schedule/schedule-task-contract.ts";
import { describeSchedule, formatInstant } from "./schedule-describe.ts";
import { ScheduleDeleteDialog } from "./schedule-delete-dialog.tsx";
import { ScheduleRunChip } from "./schedule-run-chip.tsx";
import { ScheduleCleanupButton } from "./schedule-cleanup-button.tsx";
import { ScheduleRunHistory } from "./schedule-run-history.tsx";
import { targetText, type TargetNames } from "./schedule-run-text.ts";
import { ScheduleTaskButtons } from "./schedule-task-buttons.tsx";
import { taskStatus, type TaskStatus } from "./schedule-task-status.ts";
import { useScheduleTaskActions } from "./use-schedule-task-actions.ts";

function StatusChip(props: { status: TaskStatus }): ReactElement {
  const { status } = props;

  if (status.kind === "agent_waiting") {
    return (
      <span className="status-chip schedule-chip schedule-chip-warn">Waiting for your OK</span>
    );
  }

  if (status.kind === "paused") {
    return (
      <span className="status-chip schedule-chip">
        {status.reason === null ? "Paused" : `Paused: ${status.reason}`}
      </span>
    );
  }

  return <span className="status-chip schedule-chip schedule-chip-good">On</span>;
}

function nextText(status: TaskStatus): string {
  if (status.kind !== "scheduled") {
    return "Not scheduled";
  }

  return status.next ?? "Nothing due";
}

function LastRun(props: {
  task: ScheduleTaskView;
  onOpenChat(conversationId: string): void;
  onOpenWorktrees(projectId: string): void;
}): ReactElement {
  const run = props.task.last_run;

  if (run === null) {
    return <>Never ran</>;
  }

  const chat = run.conversation_id;

  return (
    <>
      <ScheduleRunChip run={run} />
      <span className="schedule-sep" aria-hidden="true">
        ·
      </span>
      <span className="tabular">{formatInstant(run.due_at, props.task.time_zone)}</span>
      {chat !== null && (
        <button type="button" className="button small quiet" onClick={() => props.onOpenChat(chat)}>
          Open chat
        </button>
      )}
      <ScheduleCleanupButton
        run={run}
        target={props.task.target}
        onOpenWorktrees={props.onOpenWorktrees}
      />
    </>
  );
}

export function ScheduleTaskRow(props: {
  session: AppSession;
  task: ScheduleTaskView;
  names: TargetNames;
  onEdit(task: ScheduleTaskView): void;
  onOpenChat(conversationId: string): void;
  onOpenWorktrees(projectId: string): void;
}): ReactElement {
  const { task } = props;
  const actions = useScheduleTaskActions(props.session, task);
  const [deleting, setDeleting] = useState(false);
  const status = taskStatus(task);
  const failure = actions.command.state;

  return (
    <li className="schedule-task">
      <div className="schedule-task-head">
        <h3 className="schedule-task-name">{task.name}</h3>
        <span className="schedule-made">
          {task.created_by === "agent" ? "Made by an agent" : "Made by you"}
        </span>
        <StatusChip status={status} />
      </div>
      {status.kind === "agent_waiting" && (
        <p className="schedule-waiting">
          An agent made this task. Nothing runs until you enable it.
        </p>
      )}
      <dl className="schedule-facts">
        <dt>Runs</dt>
        <dd>{describeSchedule(task.schedule, task.time_zone)}</dd>
        <dt>Next</dt>
        <dd>{nextText(status)}</dd>
        <dt>Sends to</dt>
        <dd>{targetText(task.target, props.names)}</dd>
        <dt>Last run</dt>
        <dd>
          <LastRun
            task={task}
            onOpenChat={props.onOpenChat}
            onOpenWorktrees={props.onOpenWorktrees}
          />
        </dd>
      </dl>
      {failure.kind === "failed" && !deleting && (
        <p className="form-error" role="alert">
          {failure.message}
        </p>
      )}
      <ScheduleTaskButtons
        task={task}
        status={status}
        actions={actions}
        onEdit={() => props.onEdit(task)}
        onDelete={() => setDeleting(true)}
      />
      <ScheduleRunHistory
        session={props.session}
        task={task}
        onOpenChat={props.onOpenChat}
        onOpenWorktrees={props.onOpenWorktrees}
      />
      {deleting && (
        <ScheduleDeleteDialog
          name={task.name}
          state={failure}
          onConfirm={() => void actions.remove()}
          onClose={() => {
            actions.command.reset();
            setDeleting(false);
          }}
        />
      )}
    </li>
  );
}

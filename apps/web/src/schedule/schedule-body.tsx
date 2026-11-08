import { useQuery } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { StateArt, ZEN_GARDEN } from "../art/state-art.tsx";
import { MAX_ENABLED_TASKS } from "../contract/schedule/schedule-task-contract.ts";
import { UsageLoadFailed, UsageLoading, UsageRefreshLine } from "../usage/usage-query-status.tsx";
import { ScheduleEditor } from "./schedule-editor.tsx";
import { scheduleListQuery } from "./schedule-queries.ts";
import { ScheduleTaskRow } from "./schedule-task-row.tsx";
import type { EditorTarget } from "./use-schedule-editor.ts";
import { useScheduleNames } from "./use-schedule-names.ts";

type EditorState = { kind: "closed" } | EditorTarget;

export function ScheduleBody(props: {
  session: AppSession;
  onOpenChat(conversationId: string): void;
  onOpenWorktrees(projectId: string): void;
}): ReactElement {
  const { session } = props;
  const query = useQuery(scheduleListQuery(session, "open"));
  const names = useScheduleNames(session);
  const [editor, setEditor] = useState<EditorState>({ kind: "closed" });
  const tasks = query.data?.tasks;
  const enabled = tasks?.filter((task) => task.enabled).length ?? 0;

  return (
    <section aria-labelledby="schedule-title" aria-busy={query.isPending}>
      <div className="schedule-bar">
        <h2 id="schedule-title" className="view-subtitle">
          Scheduled tasks
        </h2>
        {tasks !== undefined && (
          <span className="schedule-count tabular">
            {enabled} of {MAX_ENABLED_TASKS} on
          </span>
        )}
        <button
          type="button"
          className="button small primary"
          onClick={() => setEditor({ kind: "create" })}
        >
          New task
        </button>
      </div>
      <UsageLoading query={query} text="Loading scheduled tasks…" />
      {query.isError && tasks === undefined && (
        <UsageLoadFailed what="Scheduled tasks" query={query} />
      )}
      {tasks !== undefined && tasks.length === 0 && (
        <StateArt art={ZEN_GARDEN} title="Nothing scheduled" className="view-state">
          <p>Send a saved prompt on a timer, once or on repeat, into a chat or a new one.</p>
          <button
            type="button"
            className="button primary"
            onClick={() => setEditor({ kind: "create" })}
          >
            New task
          </button>
        </StateArt>
      )}
      {tasks !== undefined && tasks.length > 0 && (
        <ul className="schedule-list">
          {tasks.map((task) => (
            <ScheduleTaskRow
              key={task.task_id}
              session={session}
              task={task}
              names={names.names}
              onEdit={(chosen) => setEditor({ kind: "edit", task: chosen })}
              onOpenChat={props.onOpenChat}
              onOpenWorktrees={props.onOpenWorktrees}
            />
          ))}
        </ul>
      )}
      {tasks !== undefined && <UsageRefreshLine query={query} shown="these tasks" />}
      {editor.kind !== "closed" && (
        <ScheduleEditor
          session={session}
          target={editor}
          names={names}
          onClose={() => setEditor({ kind: "closed" })}
        />
      )}
    </section>
  );
}

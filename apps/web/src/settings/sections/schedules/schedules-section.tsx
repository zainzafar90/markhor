import { useState, type ReactElement } from "react";
import { useQuery } from "@tanstack/react-query";

import type { AppSession } from "../../../app/app-session.ts";
import { useEnvironments } from "../../../environments/environments-context.tsx";
import { scheduleListQuery } from "../../../schedule/schedule-queries.ts";
import { describeSchedule } from "../../../schedule/schedule-describe.ts";
import { SettingsGroup, SettingsProblem, SettingsRow } from "../../page/settings-row.tsx";
import { SettingsSelect } from "../../page/settings-select.tsx";
import type { SettingsScope } from "../../page/settings-scope.ts";
import { pickServer } from "../../page/settings-target.ts";

function TaskRows(props: { session: AppSession }): ReactElement {
  const query = useQuery(scheduleListQuery(props.session, "open"));

  if (query.isError) {
    return <SettingsProblem>Couldn't load the schedule.</SettingsProblem>;
  }

  if (query.data === undefined) {
    return <p className="settings-note">Loading…</p>;
  }

  if (query.data.tasks.length === 0) {
    return <p className="settings-note">No scheduled tasks on this server.</p>;
  }

  return (
    <SettingsGroup>
      {query.data.tasks.map((task) => (
        <SettingsRow
          key={task.task_id}
          title={task.name}
          note={describeSchedule(task.schedule, task.time_zone)}
        >
          <span className={task.enabled ? "badge badge-green" : "badge badge-dot"}>
            {task.enabled ? "On" : "Paused"}
          </span>
        </SettingsRow>
      ))}
    </SettingsGroup>
  );
}

export function SchedulesSection(props: { scope: SettingsScope }): ReactElement {
  const { sessions } = useEnvironments();
  const [picked, setPicked] = useState<string | null>(null);
  const found = pickServer(
    sessions.map((session) => ({ key: session.environment.key, session })),
    picked,
    props.scope.envKey,
  );

  if (found.kind === "none") {
    return <p className="settings-note">No server is paired.</p>;
  }

  if (found.kind === "unavailable") {
    return <p className="settings-note">That server isn't available. It may be switched off.</p>;
  }

  const { session } = found.server;
  const envKey = session.environment.key;

  return (
    <>
      <SettingsGroup>
        {sessions.length > 1 && (
          <SettingsRow title="Server" note="Each server has its own schedule.">
            <SettingsSelect
              label="Server"
              value={envKey}
              choices={sessions.map((each) => ({
                value: each.environment.key,
                label: each.environment.label,
              }))}
              onChange={setPicked}
            />
          </SettingsRow>
        )}
        <SettingsRow title="Edit schedule" note="Add, pause or run tasks, and see their history.">
          <button
            type="button"
            className="button small"
            onClick={() => props.scope.showView({ kind: "schedule", envKey })}
          >
            Open schedule
          </button>
        </SettingsRow>
      </SettingsGroup>
      <TaskRows key={envKey} session={session} />
    </>
  );
}

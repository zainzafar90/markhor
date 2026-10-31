import { useQuery } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import type { AppSession } from "../../app/app-session.ts";
import { devicesQuery } from "../../devices/devices-queries.ts";
import { useEnvironments } from "../../environments/environments-context.tsx";
import { canEditWorktreeSettings } from "../../worktrees/settings/worktree-settings-access.ts";
import { worktreeSettingsQuery } from "../../worktrees/worktree-queries.ts";
import { SettingsGroup, SettingsProblem, SettingsRow } from "../page/settings-row.tsx";
import { SettingsSelect } from "../page/settings-select.tsx";
import type { SettingsScope } from "../page/settings-scope.ts";
import { pickServer } from "../page/settings-target.ts";
import { WorktreeGlobalRows } from "./worktrees-global-rows.tsx";
import { WorktreeProjectBlock } from "./worktrees-project-block.tsx";

function ServerPick(props: {
  sessions: readonly AppSession[];
  value: string;
  onChange(key: string): void;
}): ReactElement | null {
  if (props.sessions.length < 2) {
    return null;
  }

  return (
    <SettingsGroup>
      <SettingsRow title="Server" note="Worktrees belong to one server; these rows are its own.">
        <SettingsSelect
          label="Server"
          value={props.value}
          choices={props.sessions.map((session) => ({
            value: session.environment.key,
            label: session.environment.label,
          }))}
          onChange={props.onChange}
        />
      </SettingsRow>
    </SettingsGroup>
  );
}

function ServerBody(props: { session: AppSession; projectId: string | null }): ReactElement {
  const query = useQuery(worktreeSettingsQuery(props.session));
  const devices = useQuery(devicesQuery(props.session));
  const readOnly = !canEditWorktreeSettings(devices.data);

  if (query.isPending) {
    return <p className="settings-note">Reading settings…</p>;
  }

  if (query.isError) {
    return <SettingsProblem>Couldn't read settings: {query.error.message}</SettingsProblem>;
  }

  return (
    <>
      <SettingsGroup
        title="On this server"
        note={readOnly ? "Read-only: only owner devices can change these." : undefined}
      >
        <WorktreeGlobalRows session={props.session} settings={query.data} readOnly={readOnly} />
      </SettingsGroup>
      <WorktreeProjectBlock
        session={props.session}
        projectId={props.projectId}
        readOnly={readOnly}
      />
    </>
  );
}

export function WorktreesSection(props: { scope: SettingsScope }): ReactElement {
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

  return (
    <>
      <ServerPick sessions={sessions} value={session.environment.key} onChange={setPicked} />
      <ServerBody
        key={session.environment.key}
        session={session}
        projectId={session.environment.key === props.scope.envKey ? props.scope.projectId : null}
      />
    </>
  );
}

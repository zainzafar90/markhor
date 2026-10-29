import { useQuery } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import type { AppSession } from "../../app/app-session.ts";
import { devicesQuery } from "../../devices/devices-queries.ts";
import { useEnvironments } from "../../environments/environments-context.tsx";
import { ModalDialog } from "../../shell/modal-dialog.tsx";
import { WorktreeEnvCopy } from "./worktree-env-copy.tsx";
import { worktreeSettingsQuery } from "../worktree-queries.ts";
import { WorktreeSettingsForm } from "./worktree-settings-form.tsx";
import { canEditWorktreeSettings } from "./worktree-settings-access.ts";
import "./worktree-settings.css";
import "../worktree-fields.css";

function ServerPick(props: {
  sessions: readonly AppSession[];
  value: string;
  onChange(key: string): void;
}): ReactElement | null {
  if (props.sessions.length < 2) {
    return null;
  }

  return (
    <div className="form-field">
      <label htmlFor="wt-server">Server</label>
      <select id="wt-server" value={props.value} onChange={(e) => props.onChange(e.target.value)}>
        {props.sessions.map((session) => (
          <option key={session.environment.key} value={session.environment.key}>
            {session.environment.label}
          </option>
        ))}
      </select>
    </div>
  );
}

function Panel(props: { session: AppSession }): ReactElement {
  const query = useQuery(worktreeSettingsQuery(props.session));
  const devices = useQuery(devicesQuery(props.session));
  const readOnly = !canEditWorktreeSettings(devices.data);

  if (query.isPending) {
    return <p className="modal-text">Reading settings…</p>;
  }

  if (query.isError) {
    return (
      <p className="modal-text" role="status">
        Couldn't read settings: {query.error.message}
      </p>
    );
  }

  return (
    <>
      {readOnly && <p className="modal-text">Read-only: only owner devices can change settings.</p>}
      {devices.isError && (
        <p className="form-error" role="alert">
          {devices.error.message}
        </p>
      )}
      <WorktreeSettingsForm
        key={props.session.environment.key}
        session={props.session}
        settings={query.data}
        readOnly={readOnly}
      />
      <h3 className="wt-section label">Files copied into new worktrees</h3>
      <WorktreeEnvCopy session={props.session} readOnly={readOnly} />
    </>
  );
}

/* per server: what one server's worktrees are named, kept and cleaned */
export function WorktreeSettingsDialog(props: { onClose(): void }): ReactElement {
  const { sessions } = useEnvironments();
  const [key, setKey] = useState<string | null>(null);
  const session = sessions.find((each) => each.environment.key === key) ?? sessions[0];

  return (
    <ModalDialog title="Worktree settings" onClose={props.onClose} wide>
      {session ? (
        <>
          <ServerPick sessions={sessions} value={session.environment.key} onChange={setKey} />
          <Panel session={session} />
        </>
      ) : (
        <p className="modal-text">No server is paired.</p>
      )}
    </ModalDialog>
  );
}

import { useState, type ReactElement } from "react";

import { useEnvironments } from "../../environments/environments-context.tsx";
import {
  readEditor,
  readSshHost,
  saveEditor,
  saveSshHost,
  type EditorChoice,
} from "../../file-links/editor-preferences.ts";
import { isLocalEnvironment, suggestedSshHost } from "../../file-links/editor-site.ts";
import { isTouchOnly } from "../../file-links/touch-device.ts";
import { deviceStorage } from "../device-storage.ts";
import { SettingsGroup, SettingsProblem, SettingsRow } from "../page/settings-row.tsx";
import { SettingsSelect, type SelectChoice } from "../page/settings-select.tsx";

const CHOICES: readonly SelectChoice<EditorChoice>[] = [
  { value: "vscode", label: "VS Code" },
  { value: "cursor", label: "Cursor" },
  { value: "zed", label: "Zed" },
  { value: "none", label: "None (copy the path)" },
];

function isChoice(value: string): value is EditorChoice {
  return CHOICES.some((choice) => choice.value === value);
}

/* the field appears on click; one row per machine */
function SshHostRow(props: { envKey: string; label: string }): ReactElement {
  const suggested = suggestedSshHost(props.envKey);
  const [host, setHost] = useState(() => readSshHost(deviceStorage(), props.envKey) ?? suggested);
  const [editing, setEditing] = useState(false);
  const [failed, setFailed] = useState(false);
  const shown = host.trim() === "" ? "your-host" : host.trim();

  function save(): void {
    setFailed(!saveSshHost(deviceStorage(), props.envKey, host));
    setEditing(false);
  }

  return (
    <>
      <SettingsRow
        title={`SSH host for ${props.label}`}
        note={
          <>
            Needs <code>Host {shown}</code> in <code>~/.ssh/config</code> on this device.
          </>
        }
      >
        {editing ? (
          <input
            className="settings-input"
            aria-label={`SSH host for ${props.label}`}
            autoFocus
            autoComplete="off"
            autoCapitalize="none"
            spellCheck={false}
            placeholder="name in ~/.ssh/config"
            value={host}
            onChange={(event) => setHost(event.target.value)}
            onBlur={save}
            onKeyDown={(event) => event.key === "Enter" && save()}
          />
        ) : (
          <>
            <span className="settings-unit">{host.trim() === "" ? "Not set" : host}</span>
            <button type="button" className="button small" onClick={() => setEditing(true)}>
              Edit
            </button>
          </>
        )}
      </SettingsRow>
      {failed && <SettingsProblem>This browser would not save the host.</SettingsProblem>}
    </>
  );
}

/* per device; a phone cannot open an editor */
export function EditorRows(): ReactElement | null {
  const { sessions } = useEnvironments();
  const [choice, setChoice] = useState(() => readEditor(deviceStorage()));
  const [failed, setFailed] = useState(false);
  const remote = sessions.filter((session) => !isLocalEnvironment(session.environment.key));

  if (isTouchOnly()) {
    return null;
  }

  function choose(value: string): void {
    if (!isChoice(value)) {
      return;
    }

    setChoice(value);
    setFailed(!saveEditor(deviceStorage(), value));
  }

  return (
    <SettingsGroup title="Files">
      <SettingsRow
        title="Open files in"
        note="Cmd-click a file path. A browser asks once before it opens the editor."
      >
        <SettingsSelect label="Open files in" choices={CHOICES} value={choice} onChange={choose} />
      </SettingsRow>
      {failed && <SettingsProblem>This browser would not save the choice.</SettingsProblem>}
      {choice !== "none" &&
        remote.map((session) => (
          <SshHostRow
            key={session.environment.key}
            envKey={session.environment.key}
            label={session.environment.label}
          />
        ))}
    </SettingsGroup>
  );
}

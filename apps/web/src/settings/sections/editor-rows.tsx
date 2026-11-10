import { useEffect, useState, type ReactElement } from "react";

import { useEnvironments } from "../../environments/environments-context.tsx";
import {
  readEditor,
  readSshHost,
  saveEditor,
  saveSshHost,
  type EditorChoice,
} from "../../file-links/editor-preferences.ts";
import {
  listInstalledEditors,
  offeredEditors,
  shownChoice,
  type InstalledEditors,
} from "../../file-links/open-in/editor-installed.ts";
import { EDITOR_NAMES } from "../../file-links/open-in/open-in-items.ts";
import { isLocalEnvironment, suggestedSshHost } from "../../file-links/editor-site.ts";
import { isTouchOnly } from "../../file-links/touch-device.ts";
import { deviceStorage } from "../device-storage.ts";
import { SettingsGroup, SettingsProblem, SettingsRow } from "../page/settings-row.tsx";
import { SettingsSelect, type SelectChoice } from "../page/settings-select.tsx";

function choicesFor(installed: InstalledEditors): readonly SelectChoice<EditorChoice>[] {
  return [
    ...offeredEditors(installed).map((editor) => ({ value: editor, label: EDITOR_NAMES[editor] })),
    { value: "none", label: "None (copy the path)" },
  ];
}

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
  const [installed, setInstalled] = useState<InstalledEditors>(null);
  const choices = choicesFor(installed);
  const remote = sessions.filter((session) => !isLocalEnvironment(session.environment.key));

  useEffect(() => {
    if (!isTouchOnly()) {
      void listInstalledEditors().then(setInstalled);
    }
  }, []);

  if (isTouchOnly()) {
    return null;
  }

  function choose(value: string): void {
    const picked = choices.find((option) => option.value === value)?.value;

    if (picked === undefined) {
      return;
    }

    setChoice(picked);
    setFailed(!saveEditor(deviceStorage(), picked));
  }

  return (
    <SettingsGroup title="Files">
      <SettingsRow
        title="Open files in"
        note={
          installed?.length === 0
            ? "No supported editor found on this device. Clicking a file path copies it."
            : "Cmd-click a file path. A browser asks once before it opens the editor."
        }
      >
        <SettingsSelect
          label="Open files in"
          choices={choices}
          value={shownChoice(choice, installed)}
          onChange={choose}
        />
      </SettingsRow>
      {failed && <SettingsProblem>This browser would not save the choice.</SettingsProblem>}
      {shownChoice(choice, installed) !== "none" &&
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

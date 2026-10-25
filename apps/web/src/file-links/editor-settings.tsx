import { useId, useState, type ReactElement } from "react";

import { useEnvironments } from "../environments/environments-context.tsx";
import { deviceStorage } from "../markdown/code-run-setting.ts";
import {
  readEditor,
  readSshHost,
  saveEditor,
  saveSshHost,
  type EditorChoice,
} from "./editor-preferences.ts";
import { isLocalEnvironment, suggestedSshHost } from "./editor-site.ts";
import { EDITORS } from "./editor-url.ts";
import { isTouchOnly } from "./touch-device.ts";
import "../styles/file-links.css";

const EDITOR_LABEL: Record<EditorChoice, string> = {
  vscode: "VS Code",
  cursor: "Cursor",
  zed: "Zed",
  none: "None (copy the path)",
};

const CHOICES: readonly EditorChoice[] = [...EDITORS, "none"];

function isChoice(value: string): value is EditorChoice {
  return CHOICES.some((choice) => choice === value);
}

function SshHostField(props: { envKey: string; label: string }): ReactElement {
  const id = useId();
  const suggested = suggestedSshHost(props.envKey);
  const [host, setHost] = useState(() => readSshHost(deviceStorage(), props.envKey) ?? suggested);
  const [failed, setFailed] = useState(false);
  const shown = host.trim() === "" ? "your-host" : host.trim();

  function save(): void {
    setFailed(!saveSshHost(deviceStorage(), props.envKey, host));
  }

  return (
    <div className="editor-setting-row">
      <label htmlFor={id}>SSH host for {props.label}</label>
      <input
        id={id}
        type="text"
        autoComplete="off"
        autoCapitalize="none"
        spellCheck={false}
        placeholder="name in ~/.ssh/config"
        value={host}
        onChange={(event) => setHost(event.target.value)}
        onBlur={save}
      />
      <p className="sidebar-hint">
        Needs <code>Host {shown}</code> in <code>~/.ssh/config</code> on this device.
      </p>
      {failed && (
        <p className="form-error" role="alert">
          This browser would not save the host.
        </p>
      )}
    </div>
  );
}

/* per device; a phone cannot open an editor */
export function EditorSettings(): ReactElement | null {
  const id = useId();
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
    <section className="editor-setting" aria-labelledby={id}>
      <label id={id} htmlFor={`${id}-select`}>
        Open files in
      </label>
      <select id={`${id}-select`} value={choice} onChange={(event) => choose(event.target.value)}>
        {CHOICES.map((each) => (
          <option key={each} value={each}>
            {EDITOR_LABEL[each]}
          </option>
        ))}
      </select>
      <p className="sidebar-hint">
        Cmd-click a file path. A browser asks once before it opens the editor.
      </p>
      {failed && (
        <p className="form-error" role="alert">
          This browser would not save the choice.
        </p>
      )}
      {choice !== "none" &&
        remote.map((session) => (
          <SshHostField
            key={session.environment.key}
            envKey={session.environment.key}
            label={session.environment.label}
          />
        ))}
    </section>
  );
}

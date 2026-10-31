import { useId, useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { useEnvironments, useEnvironmentStatuses } from "../environments/environments-context.tsx";
import { FolderBrowser } from "../projects/folder-browser.tsx";
import { useProjectSubmit } from "../projects/use-project-submit.ts";
import { SelectField } from "../ui/select-field.tsx";

export type OnboardingProjectItem = {
  envKey: string;
  envLabel: string;
  projectId: string;
  name: string;
};

function AddFolder(props: { session: AppSession; onDone(): void; onCancel(): void }): ReactElement {
  const { session } = props;
  const { state, submit } = useProjectSubmit(session, props.onDone);

  return (
    <>
      <FolderBrowser
        session={session}
        chooseLabel={state.kind === "busy" ? "Opening…" : "Open this folder"}
        onChoose={(path) =>
          submit((projectId) =>
            session.api.openProject({
              project_id: projectId,
              path,
              name: null,
              default_harness: null,
            }),
          )
        }
      />
      {state.kind === "failed" && (
        <p className="form-error" role="alert">
          {state.message}
        </p>
      )}
      <button type="button" className="button small" onClick={props.onCancel}>
        Cancel
      </button>
    </>
  );
}

function MachinePick(props: { value: string; onChange(key: string): void }): ReactElement {
  const id = useId();
  const { sessions } = useEnvironments();
  const statuses = useEnvironmentStatuses();

  return (
    <div className="form-field form-inline">
      <label htmlFor={id}>Runs on</label>
      <SelectField
        id={id}
        label="Runs on"
        value={props.value}
        choices={sessions.map((each) => ({
          value: each.environment.key,
          label:
            each.environment.label +
            (statuses.get(each.environment.key) === "online" ? "" : " (offline)"),
          disabled: statuses.get(each.environment.key) !== "online",
        }))}
        onChange={props.onChange}
      />
    </div>
  );
}

/* the folder browser, on the machine the user picks */
export function OnboardingAddFolder(props: { onDone(): void }): ReactElement | null {
  const { sessions } = useEnvironments();
  const [envKey, setEnvKey] = useState(sessions[0]?.environment.key ?? "");
  const session = sessions.find((each) => each.environment.key === envKey) ?? sessions[0];

  if (session === undefined) {
    return null;
  }

  return (
    <>
      {sessions.length > 1 && <MachinePick value={session.environment.key} onChange={setEnvKey} />}
      <AddFolder
        key={session.environment.key}
        session={session}
        onDone={props.onDone}
        onCancel={props.onDone}
      />
    </>
  );
}

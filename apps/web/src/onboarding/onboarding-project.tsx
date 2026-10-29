import { useId, useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { useEnvironments, useEnvironmentStatuses } from "../environments/environments-context.tsx";
import { FolderBrowser } from "../projects/folder-browser.tsx";
import { useProjectSubmit } from "../projects/use-project-submit.ts";
import { DeckProjectIcon } from "../deck/deck-project-icon.tsx";
import { CabinetFigure } from "./objects/cabinet-figure.tsx";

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
    <div className="onboarding-drop">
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
    </div>
  );
}

function MachinePick(props: { value: string; onChange(key: string): void }): ReactElement {
  const id = useId();
  const { sessions } = useEnvironments();
  const statuses = useEnvironmentStatuses();

  return (
    <div className="form-field form-inline">
      <label htmlFor={id}>Runs on</label>
      <select id={id} value={props.value} onChange={(event) => props.onChange(event.target.value)}>
        {sessions.map((each) => {
          const online = statuses.get(each.environment.key) === "online";

          return (
            <option key={each.environment.key} value={each.environment.key} disabled={!online}>
              {each.environment.label}
              {online ? "" : " (offline)"}
            </option>
          );
        })}
      </select>
    </div>
  );
}

export function OnboardingProject(props: {
  projects: readonly OnboardingProjectItem[];
  adding: boolean;
  onAdding(adding: boolean): void;
}): ReactElement {
  const { sessions } = useEnvironments();
  const [envKey, setEnvKey] = useState(sessions[0]?.environment.key ?? "");
  const session = sessions.find((each) => each.environment.key === envKey) ?? sessions[0];

  return (
    <div className="onboarding-project">
      <div className="onboarding-project-art">
        <CabinetFigure open={props.projects.length > 0} />
      </div>
      <div className="onboarding-project-main">
        {props.projects.length === 0 && !props.adding && (
          <p className="onboarding-note">Add a folder to pull its drawer out.</p>
        )}
        {props.projects.length > 0 && (
          <ul className="onboarding-list" aria-label="Projects">
            {props.projects.map((project) => (
              <li key={`${project.envKey}:${project.projectId}`} className="onboarding-row">
                <span className="onboarding-row-name">
                  <DeckProjectIcon projectId={project.projectId} name={project.name} />
                  {project.name}
                </span>
                <span className="onboarding-row-status">on {project.envLabel}</span>
              </li>
            ))}
          </ul>
        )}
        {props.adding && session && (
          <>
            {sessions.length > 1 && (
              <MachinePick value={session.environment.key} onChange={setEnvKey} />
            )}
            <AddFolder
              key={session.environment.key}
              session={session}
              onDone={() => props.onAdding(false)}
              onCancel={() => props.onAdding(false)}
            />
          </>
        )}
        {props.projects.length > 0 && !props.adding && (
          <button type="button" className="button small" onClick={() => props.onAdding(true)}>
            Add another folder
          </button>
        )}
      </div>
    </div>
  );
}

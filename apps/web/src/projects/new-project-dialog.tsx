import { useId, useRef, useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import { useEnvironments, useEnvironmentStatuses } from "../environments/environments-context.tsx";
import { machineSelectChoices } from "../environments/machine-select-choices.tsx";
import { ModalDialog } from "../shell/modal-dialog.tsx";
import { Segmented } from "../ui/segmented.tsx";
import { SelectField } from "../ui/select-field.tsx";
import { cancelProblem } from "./clone/clone-cancel.ts";
import { FolderBrowser } from "./folder-browser.tsx";
import { CloneProjectForm, CreateProjectForm } from "./project-forms.tsx";
import { useProjectSubmit } from "./use-project-submit.ts";

export type ProjectTab = "create" | "open" | "clone";

type Tab = ProjectTab;

const TAB_LABEL: Record<Tab, string> = { create: "Create", open: "Open folder", clone: "Clone" };

function ProjectTabs(props: { session: AppSession; tab: Tab; onClose(): void }): ReactElement {
  const [tab, setTab] = useState<Tab>(props.tab);
  const { session } = props;
  const { state, projectId: pendingId, submit } = useProjectSubmit(session, props.onClose);
  const [cancelError, setCancelError] = useState<string | null>(null);
  const attempt = useRef(0);
  const tabs: Tab[] = ["create", "open", "clone"];
  const forms = {
    session,
    state,
    projectId: pendingId,
    onCreate: (name: string, harness: Harness | null) =>
      submit((projectId) =>
        session.api.createProject({ project_id: projectId, name, default_harness: harness }),
      ),
    onClone: (url: string, name: string | null, parent: string | null) => {
      attempt.current += 1;
      setCancelError(null);
      submit((projectId) =>
        session.api.cloneProject({
          project_id: projectId,
          url,
          name,
          default_harness: null,
          parent_path: parent,
        }),
      );
    },
    cancelError: state.kind === "busy" ? cancelError : null,
    onCancelClone: () => {
      const mine = attempt.current;

      setCancelError(null);
      void session.api.cancelClone(pendingId).then((result) => {
        if (mine === attempt.current) {
          setCancelError(cancelProblem(result, session.environment.label));
        }
      });
    },
  };

  return (
    <>
      <Segmented<Tab>
        label="How to add the project"
        options={tabs.map((each) => ({ value: each, label: TAB_LABEL[each] }))}
        value={tab}
        stretch
        onChange={setTab}
      />
      <div className="tab-panel">
        {tab === "create" && <CreateProjectForm {...forms} />}
        {tab === "clone" && <CloneProjectForm {...forms} />}
        {tab === "open" && (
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
          </>
        )}
      </div>
    </>
  );
}

export function NewProjectDialog(props: {
  tab?: ProjectTab;
  /* the environment the project is added to first */
  envKey?: string;
  onClose(): void;
}): ReactElement {
  const { sessions } = useEnvironments();
  const statuses = useEnvironmentStatuses();
  const envId = useId();
  const [envKey, setEnvKey] = useState(props.envKey ?? sessions[0]?.environment.key ?? "");
  const session = sessions.find((each) => each.environment.key === envKey) ?? sessions[0];

  return (
    <ModalDialog title="New project" onClose={props.onClose} wide>
      {sessions.length > 1 && (
        <div className="form-field form-inline">
          <label htmlFor={envId}>Runs on</label>
          <SelectField
            id={envId}
            label="Runs on"
            value={envKey}
            choices={machineSelectChoices(sessions, statuses)}
            onChange={setEnvKey}
          />
        </div>
      )}
      {session && (
        <ProjectTabs
          key={session.environment.key}
          session={session}
          tab={props.tab ?? "create"}
          onClose={props.onClose}
        />
      )}
    </ModalDialog>
  );
}

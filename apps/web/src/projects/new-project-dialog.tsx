import { useId, useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { Harness } from "../contract/harness-contract.ts";
import { useEnvironments, useEnvironmentStatuses } from "../environments/environments-context.tsx";
import { ModalDialog } from "../shell/modal-dialog.tsx";
import { FolderBrowser } from "./folder-browser.tsx";
import { CloneProjectForm, CreateProjectForm } from "./project-forms.tsx";
import { useProjectSubmit } from "./use-project-submit.ts";

type Tab = "create" | "open" | "clone";

const TAB_LABEL: Record<Tab, string> = { create: "Create", open: "Open folder", clone: "Clone" };

function ProjectTabs(props: { session: AppSession; onClose(): void }): ReactElement {
  const [tab, setTab] = useState<Tab>("create");
  const [more, setMore] = useState(false);
  const { session } = props;
  const { state, submit } = useProjectSubmit(session, props.onClose);
  const tabs: Tab[] = more ? ["create", "open", "clone"] : ["create", "open"];
  const forms = {
    session,
    state,
    onCreate: (name: string, harness: Harness | null) =>
      submit((projectId) =>
        session.api.createProject({ project_id: projectId, name, default_harness: harness }),
      ),
    onClone: (url: string, name: string | null) =>
      submit((projectId) =>
        session.api.cloneProject({ project_id: projectId, url, name, default_harness: null }),
      ),
  };

  return (
    <>
      <div className="tabs" role="tablist" aria-label="How to add the project">
        {tabs.map((each) => (
          <button
            key={each}
            type="button"
            role="tab"
            className="tab"
            aria-selected={tab === each}
            onClick={() => setTab(each)}
          >
            {TAB_LABEL[each]}
          </button>
        ))}
        {!more && (
          <button type="button" className="tab tab-more" onClick={() => setMore(true)}>
            More…
          </button>
        )}
      </div>
      <div role="tabpanel" className="tab-panel">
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

export function NewProjectDialog(props: { onClose(): void }): ReactElement {
  const { sessions } = useEnvironments();
  const statuses = useEnvironmentStatuses();
  const envId = useId();
  const [envKey, setEnvKey] = useState(sessions[0]?.environment.key ?? "");
  const session = sessions.find((each) => each.environment.key === envKey) ?? sessions[0];

  return (
    <ModalDialog title="New project" onClose={props.onClose} wide>
      {sessions.length > 1 && (
        <div className="form-field form-inline">
          <label htmlFor={envId}>Runs on</label>
          <select id={envId} value={envKey} onChange={(event) => setEnvKey(event.target.value)}>
            {sessions.map((each) => (
              <option
                key={each.environment.key}
                value={each.environment.key}
                disabled={statuses.get(each.environment.key) !== "online"}
              >
                {each.environment.label}
                {statuses.get(each.environment.key) === "online" ? "" : " (offline)"}
              </option>
            ))}
          </select>
        </div>
      )}
      {session && (
        <ProjectTabs key={session.environment.key} session={session} onClose={props.onClose} />
      )}
    </ModalDialog>
  );
}

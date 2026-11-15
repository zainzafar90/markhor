import { useId, useState, useSyncExternalStore, type FormEvent, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type {
  Project,
  ReferenceDir,
  UpdateProject,
} from "../contract/workspace/project-contract.ts";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { AgentToolsSetting } from "../agent-tools/agent-tools-setting.tsx";
import { ScriptEditor } from "../scripts/script-editor.tsx";
import { ProjectFileBlock } from "../scripts/project-file/project-file-block.tsx";
import { ModalDialog } from "../shell/modal-dialog.tsx";
import { ProjectIconPicker } from "./icon/project-icon-picker.tsx";
import { ProjectAgentSelect } from "./project-agent-select.tsx";
import { ProjectChatDefaults, type ChatDefaults } from "./project-chat-defaults.tsx";
import { displayNameProblem, hintProblem, keepsReferences } from "./project-rules.ts";
import { ReferenceEditor } from "./reference-editor.tsx";
import { RemoveProject } from "./remove-project.tsx";
import { useProjectSubmit } from "./use-project-submit.ts";

function changes(
  project: Project,
  name: string,
  harness: Harness,
  references: ReferenceDir[],
  defaults: ChatDefaults,
): UpdateProject {
  return {
    ...defaultChanges(project, defaults),
    name: name === project.name ? null : name,
    default_harness: harness === project.default_harness ? null : harness,
    references:
      JSON.stringify(references) === JSON.stringify(project.references) ? null : references,
  };
}

/* absent: unchanged; null: cleared */
function defaultChanges(
  project: Project,
  defaults: ChatDefaults,
): Pick<UpdateProject, "default_acp_agent" | "default_account_id"> {
  const agent = project.default_acp_agent ?? null;
  const account = project.default_account_id ?? null;

  return {
    ...(defaults.acpAgent === agent ? {} : { default_acp_agent: defaults.acpAgent }),
    ...(defaults.accountId === account ? {} : { default_account_id: defaults.accountId }),
  };
}

function nothingChanged(body: UpdateProject): boolean {
  return (
    body.name === null &&
    body.default_harness === null &&
    body.references === null &&
    body.default_acp_agent === undefined &&
    body.default_account_id === undefined
  );
}

export function ProjectSettingsDialog(props: {
  envKey: string;
  project: Project | null;
  openChats: number;
  onClose(): void;
}): ReactElement {
  const environments = useEnvironments();
  const session = sessionFor(environments, props.envKey);
  const { project } = props;

  if (!session || !project) {
    return (
      <ModalDialog title="Project settings" onClose={props.onClose}>
        <p className="modal-text">This project isn't loaded here any more. Close and try again.</p>
      </ModalDialog>
    );
  }

  return (
    <ModalDialog title={`${project.name} settings`} onClose={props.onClose} wide>
      <SettingsForm
        session={session}
        project={project}
        openChats={props.openChats}
        onClose={props.onClose}
      />
    </ModalDialog>
  );
}

function SettingsForm(props: {
  session: AppSession;
  project: Project;
  openChats: number;
  onClose(): void;
}): ReactElement {
  const nameId = useId();
  const { project, session } = props;
  const [name, setName] = useState(project.name);
  const [harness, setHarness] = useState<Harness>(project.default_harness);
  const [defaults, setDefaults] = useState<ChatDefaults>({
    acpAgent: project.default_acp_agent ?? null,
    accountId: project.default_account_id ?? null,
  });
  const [references, setReferences] = useState<ReferenceDir[]>(project.references);
  const { state, submit } = useProjectSubmit(session, props.onClose);
  const { environment } = useSyncExternalStore(session.sync.subscribe, session.sync.snapshot);
  const nameProblem = displayNameProblem(name);
  const hintsOk = references.every((each) => each.hint === null || hintProblem(each.hint) === null);

  function save(event: FormEvent): void {
    event.preventDefault();

    const body = changes(project, name, harness, references, defaults);

    if (nothingChanged(body)) {
      props.onClose();
      return;
    }

    submit(() => session.api.updateProject(project.project_id, body));
  }

  return (
    <form className="project-form" onSubmit={save}>
      <div className="form-field">
        <label htmlFor={nameId}>Name</label>
        <input
          id={nameId}
          value={name}
          autoComplete="off"
          autoCorrect="off"
          autoCapitalize="none"
          spellCheck={false}
          onChange={(event) => setName(event.target.value)}
        />
        <p className="form-hint">
          Renaming never moves <code>{project.path}</code>.
        </p>
        {nameProblem && <p className="form-error">{nameProblem}</p>}
      </div>
      <ProjectAgentSelect
        session={session}
        value={harness}
        allowDefault={false}
        onChange={(next) => next && setHarness(next)}
      />
      <ProjectChatDefaults
        session={session}
        harness={harness}
        value={defaults}
        onChange={setDefaults}
      />
      <details className="project-more">
        <summary>More</summary>
        <div className="project-more-body">
          {keepsReferences(environment, harness) && (
            <ReferenceEditor
              session={session}
              projectPath={project.path}
              references={references}
              onChange={setReferences}
            />
          )}
          <AgentToolsSetting session={session} projectId={project.project_id} />
          <ProjectIconPicker session={session} projectId={project.project_id} />
          <ScriptEditor session={session} projectId={project.project_id} />
          <ProjectFileBlock session={session} projectId={project.project_id} />
        </div>
      </details>
      {state.kind === "failed" && (
        <p className="form-error" role="alert">
          {state.message}
        </p>
      )}
      <div className="modal-actions">
        <RemoveProject
          session={session}
          project={project}
          openChats={props.openChats}
          onRemoved={props.onClose}
        />
        <button type="button" className="button quiet" onClick={props.onClose}>
          Cancel
        </button>
        <button
          type="submit"
          className="button primary"
          disabled={nameProblem !== null || !hintsOk || state.kind === "busy"}
        >
          {state.kind === "busy" ? "Saving…" : "Save"}
        </button>
      </div>
    </form>
  );
}

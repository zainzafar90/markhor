import { useId, useState, type FormEvent, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import { CloneProgressRow } from "./clone/clone-progress-row.tsx";
import { CloneParentField } from "./clone/clone-parent-field.tsx";
import { ProjectAgentSelect } from "./project-agent-select.tsx";
import { cloneFolderName, cloneUrlProblem, folderNameProblem } from "./project-rules.ts";
import type { SubmitState } from "./use-project-submit.ts";

type FormProps = {
  session: AppSession;
  state: SubmitState;
  projectId: string;
  onCreate(name: string, harness: Harness | null): void;
  onClone(url: string, name: string | null, parent: string | null): void;
  cancelError: string | null;
  onCancelClone(): void;
};

function Problem(props: { state: SubmitState; local: string | null }): ReactElement | null {
  const message = props.local ?? (props.state.kind === "failed" ? props.state.message : null);

  return message === null ? null : (
    <p className="form-error" role="alert">
      {message}
    </p>
  );
}

export function CreateProjectForm(props: FormProps): ReactElement {
  const nameId = useId();
  const [name, setName] = useState("");
  const [harness, setHarness] = useState<Harness | null>(null);
  const [touched, setTouched] = useState(false);
  const problem = touched ? folderNameProblem(name.trim()) : null;

  function submit(event: FormEvent): void {
    event.preventDefault();
    setTouched(true);

    if (folderNameProblem(name.trim()) === null) {
      props.onCreate(name.trim(), harness);
    }
  }

  return (
    <form className="project-form" onSubmit={submit}>
      <div className="form-field">
        <label htmlFor={nameId}>Folder name</label>
        <input
          id={nameId}
          value={name}
          autoComplete="off"
          autoCorrect="off"
          autoCapitalize="none"
          spellCheck={false}
          placeholder="my-site"
          onChange={(event) => setName(event.target.value)}
        />
        <p className="form-hint">
          Makes <code>~/projects/{name.trim() || "name"}</code> with git and an empty first commit.
        </p>
      </div>
      <ProjectAgentSelect
        session={props.session}
        value={harness}
        allowDefault
        onChange={setHarness}
      />
      <Problem state={props.state} local={problem} />
      <div className="modal-actions">
        <button type="submit" className="button primary" disabled={props.state.kind === "busy"}>
          {props.state.kind === "busy" ? "Creating…" : "Create project"}
        </button>
      </div>
    </form>
  );
}

export function CloneProjectForm(props: FormProps): ReactElement {
  const urlId = useId();
  const nameId = useId();
  const [url, setUrl] = useState("");
  const [name, setName] = useState("");
  const [parent, setParent] = useState<string | null>(null);
  const [touched, setTouched] = useState(false);
  const folder = name.trim() || cloneFolderName(url.trim());
  const problem = touched ? (cloneUrlProblem(url.trim()) ?? folderNameProblem(folder)) : null;

  function submit(event: FormEvent): void {
    event.preventDefault();
    setTouched(true);

    if (cloneUrlProblem(url.trim()) === null && folderNameProblem(folder) === null) {
      props.onClone(url.trim(), name.trim() === "" ? null : name.trim(), parent);
    }
  }

  return (
    <form className="project-form" onSubmit={submit}>
      <div className="form-field">
        <label htmlFor={urlId}>Git URL</label>
        <input
          id={urlId}
          value={url}
          type="text"
          inputMode="url"
          autoComplete="off"
          autoCorrect="off"
          autoCapitalize="none"
          spellCheck={false}
          placeholder="owner/repo or git@github.com:you/repo.git"
          onChange={(event) => setUrl(event.target.value)}
        />
        <p className="form-hint">
          Takes a git URL or GitHub owner/repo. Clones with this machine's own git login; Markhor
          stores no credentials.
        </p>
      </div>
      <div className="form-field">
        <label htmlFor={nameId}>Folder name (optional)</label>
        <input
          id={nameId}
          value={name}
          autoComplete="off"
          autoCorrect="off"
          autoCapitalize="none"
          spellCheck={false}
          placeholder={cloneFolderName(url.trim()) || "repo"}
          onChange={(event) => setName(event.target.value)}
        />
      </div>
      <CloneParentField session={props.session} value={parent} onChange={setParent} />
      <Problem state={props.state} local={problem ?? props.cancelError} />
      <CloneProgressRow projectId={props.projectId} busy={props.state.kind === "busy"} />
      <div className="modal-actions">
        {props.state.kind === "busy" && (
          <button type="button" className="button" onClick={props.onCancelClone}>
            Cancel
          </button>
        )}
        <button type="submit" className="button primary" disabled={props.state.kind === "busy"}>
          {props.state.kind === "busy" ? "Cloning… this can take a while" : "Clone"}
        </button>
      </div>
    </form>
  );
}

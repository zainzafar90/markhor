import { useQuery } from "@tanstack/react-query";
import { useId, useState, type FormEvent, type ReactElement } from "react";

import type { MarkhorApi } from "../../api/markhor-api.ts";
import type { AppSession } from "../../app/app-session.ts";
import type { SetProjectEnvCopy } from "../../contract/worktree-settings-contract.ts";
import { projectsQuery } from "../../projects/use-projects.ts";
import { envListProblem, parseEnvList } from "./worktree-settings-draft.ts";
import { useWorktreeAction } from "../actions/use-worktree-action.ts";
import { envCopyQuery } from "../worktree-queries.ts";
import "./worktree-settings.css";
import "../worktree-fields.css";

const save = (api: MarkhorApi, projectId: string, body: SetProjectEnvCopy) =>
  api.setEnvCopy(projectId, body);

function EnvCopyEditor(props: {
  session: AppSession;
  projectId: string;
  paths: readonly string[];
  readOnly: boolean;
}): ReactElement {
  const id = useId();
  const [text, setText] = useState(props.paths.join("\n"));
  const paths = parseEnvList(text);
  const problem = envListProblem(paths);
  const unchanged = paths.join("\n") === props.paths.join("\n");
  const { state, run } = useWorktreeAction(props.session, save, undefined, {
    envCopy: props.projectId,
  });

  function submit(event: FormEvent): void {
    event.preventDefault();

    if (props.readOnly || problem !== null || unchanged) {
      return;
    }

    run(props.projectId, { paths });
  }

  return (
    <form className="project-form" onSubmit={submit}>
      <fieldset className="wt-settings-fields" disabled={props.readOnly}>
        <div className="form-field">
          <label htmlFor={id}>Files to copy</label>
          <textarea
            id={id}
            className="mono wt-paths"
            rows={4}
            value={text}
            spellCheck={false}
            placeholder=".env"
            onChange={(event) => setText(event.target.value)}
          />
          <p className="form-hint">
            One path per line, relative to the project. A fresh worktree lacks untracked files, so
            these are copied in when it is made.
          </p>
        </div>
        {problem && (
          <p className="form-error" role="alert">
            {problem}
          </p>
        )}
        {state.kind === "failed" && (
          <p className="form-error" role="alert">
            {state.message}
          </p>
        )}
        <div className="modal-actions">
          <button
            type="submit"
            className="button primary"
            disabled={problem !== null || unchanged || state.kind === "busy"}
          >
            {state.kind === "busy" ? "Saving…" : "Save list"}
          </button>
        </div>
      </fieldset>
    </form>
  );
}

function ProjectEnvCopy(props: {
  session: AppSession;
  projectId: string;
  readOnly: boolean;
}): ReactElement {
  const query = useQuery(envCopyQuery(props.session, props.projectId));

  if (query.isPending) {
    return <p className="form-hint">Reading the list…</p>;
  }

  if (query.isError) {
    return (
      <p className="form-error" role="alert">
        {query.error.message}
      </p>
    );
  }

  return (
    <EnvCopyEditor
      key={props.projectId}
      session={props.session}
      projectId={props.projectId}
      paths={query.data.paths}
      readOnly={props.readOnly}
    />
  );
}

/* per project: which untracked files a new worktree gets */
export function WorktreeEnvCopy(props: { session: AppSession; readOnly: boolean }): ReactElement {
  const id = useId();
  const projects = useQuery(projectsQuery(props.session, "", 1));
  const [picked, setPicked] = useState<string | null>(null);
  const list = projects.data?.projects ?? [];
  const projectId = picked ?? list[0]?.project_id ?? null;

  if (projectId === null) {
    return <p className="form-hint">Add a project to choose which files its worktrees copy.</p>;
  }

  return (
    <div className="wt-env">
      <div className="form-field">
        <label htmlFor={id}>Project</label>
        <select id={id} value={projectId} onChange={(event) => setPicked(event.target.value)}>
          {list.map((project) => (
            <option key={project.project_id} value={project.project_id}>
              {project.name}
            </option>
          ))}
        </select>
      </div>
      <ProjectEnvCopy session={props.session} projectId={projectId} readOnly={props.readOnly} />
    </div>
  );
}

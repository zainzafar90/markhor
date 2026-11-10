import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import type { AppSession } from "../../app/app-session.ts";
import { projectScriptsQuery } from "../script-queries.ts";
import { PROJECT_FILE_NAME, type ProjectFile } from "./project-file-contract.ts";
import { projectFileQuery } from "./project-file-query.ts";
import { fileScriptRows, viewOf } from "./project-file-rows.ts";

function Scripts(props: { file: ProjectFile; saved: Parameters<typeof fileScriptRows>[1] }) {
  const rows = fileScriptRows(props.file, props.saved);

  if (rows.length === 0) {
    return <p className="form-hint">The file defines no scripts.</p>;
  }

  return (
    <ul className="project-file-scripts">
      {rows.map(({ script, note }) => (
        <li key={script.name}>
          <span className="project-file-name">{script.name}</span>
          <code className="project-file-command">{script.command}</code>
          <span className="form-hint">
            {script.timeout_secs}s. {note}
          </span>
        </li>
      ))}
    </ul>
  );
}

function Body(props: { file: ProjectFile; saved: Parameters<typeof fileScriptRows>[1] }) {
  const view = viewOf(props.file);

  if (view.kind === "empty") {
    return (
      <p className="form-hint">
        No {PROJECT_FILE_NAME} in this project. Put one at the repo root to share scripts with
        everyone who clones it.
      </p>
    );
  }

  if (view.kind === "problem") {
    return (
      <p className="form-error" role="alert">
        {PROJECT_FILE_NAME} could not be used: {view.message}
      </p>
    );
  }

  return (
    <>
      <Scripts file={props.file} saved={props.saved} />
      {props.file.ignored.length > 0 && (
        <p className="form-hint">
          Ignored fields: <code>{props.file.ignored.join(", ")}</code>
        </p>
      )}
    </>
  );
}

/* read only; edit the file in the repo */
export function ProjectFileBlock(props: { session: AppSession; projectId: string }): ReactElement {
  const file = useQuery(projectFileQuery(props.session, props.projectId));
  const saved = useQuery(projectScriptsQuery(props.session, props.projectId));

  return (
    <fieldset className="reference-editor project-file">
      <legend>From {PROJECT_FILE_NAME}</legend>
      {file.isPending && <p className="form-hint">Reading {PROJECT_FILE_NAME}…</p>}
      {file.isError && <p className="form-error">Unavailable: {file.error.message}</p>}
      {file.data && <Body file={file.data} saved={saved.data ?? []} />}
    </fieldset>
  );
}

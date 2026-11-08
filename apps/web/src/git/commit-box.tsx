import { useId, type ReactElement } from "react";

import type { GitCommitBody } from "../contract/git/git-action-contract.ts";
import type { GitChangedFile } from "../contract/git/git-status-contract.ts";
import type { CommitDraft } from "./commit-draft.ts";
import { commitTemplate, messageToSend } from "./publish-copy.ts";

/* null files means every change, as on server */
function commitBody(
  title: string,
  files: readonly GitChangedFile[],
  ticked: ReadonlySet<string>,
  edited: string | null,
): GitCommitBody {
  const chosen = files.filter((file) => ticked.has(file.path));
  const template = commitTemplate(title, chosen);

  return {
    message: edited === null ? null : messageToSend(edited, template),
    files: chosen.length === files.length ? null : chosen.map((file) => file.path),
    confirmed: false,
    branch_off: false,
  };
}

export function CommitBox(props: {
  title: string;
  files: readonly GitChangedFile[];
  truncated: boolean;
  busy: boolean;
  draft: CommitDraft;
  onDraft(draft: CommitDraft): void;
  onCommit(body: GitCommitBody): void;
  onCancel(): void;
}): ReactElement {
  const messageId = useId();
  const { edited, unticked } = props.draft;
  const ticked = new Set(props.files.map((file) => file.path).filter((p) => !unticked.includes(p)));
  const chosen = props.files.filter((file) => ticked.has(file.path));
  const message = edited ?? commitTemplate(props.title, chosen);

  function toggle(path: string): void {
    const next = new Set(unticked);

    if (!next.delete(path)) {
      next.add(path);
    }

    props.onDraft({ edited, unticked: [...next] });
  }

  return (
    <form
      className="commit-box"
      onSubmit={(event) => {
        event.preventDefault();
        props.onCommit(commitBody(props.title, props.files, ticked, edited));
      }}
    >
      <label htmlFor={messageId} className="label">
        Commit message
      </label>
      <textarea
        id={messageId}
        rows={4}
        value={message}
        spellCheck={false}
        onChange={(event) => props.onDraft({ ...props.draft, edited: event.target.value })}
      />
      <fieldset className="commit-files">
        <legend className="label">
          Files · {chosen.length} of {props.files.length}
        </legend>
        <ul>
          {props.files.map((file) => (
            <li key={file.path}>
              <label>
                <input
                  type="checkbox"
                  checked={ticked.has(file.path)}
                  onChange={() => toggle(file.path)}
                />
                <span className={`file-status status-${file.status}`}>{file.status[0]}</span>
                <span className="panel-path">{file.path}</span>
                {file.submodule && <span className="panel-muted">submodule</span>}
              </label>
            </li>
          ))}
        </ul>
        {props.truncated && <p className="panel-muted">Only the first files are listed.</p>}
      </fieldset>
      <div className="commit-actions">
        <button type="button" className="button" onClick={props.onCancel}>
          Cancel
        </button>
        <button
          type="submit"
          className="button primary"
          disabled={props.busy || chosen.length === 0}
        >
          Commit {chosen.length} {chosen.length === 1 ? "file" : "files"}
        </button>
      </div>
    </form>
  );
}

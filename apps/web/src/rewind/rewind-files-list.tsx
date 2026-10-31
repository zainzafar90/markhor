import type { ReactElement } from "react";

import type { RestoreFile } from "../contract/transfer/checkpoint-contract.ts";

const ACTION_TEXT: Record<RestoreFile["action"], string> = {
  write: "Put back",
  delete: "Remove",
};

function note(file: RestoreFile): string | null {
  if (file.state === "changed_since") {
    return "Changed since the agent's last turn";
  }

  return file.state === "unavailable" ? "No longer saved" : null;
}

/* every saved file starts ticked; the agent's work is the default to undo */
export function RewindFilesList(props: {
  files: readonly RestoreFile[];
  skipped: readonly string[];
  unticked: ReadonlySet<string>;
  disabled: boolean;
  onToggle(path: string): void;
}): ReactElement {
  return (
    <section className="rewind-files" aria-label="Files to put back">
      <h3 className="rewind-files-title">Restore files</h3>
      <p className="rewind-files-note">
        A safety snapshot is taken first, so the files can come back with Undo.
      </p>
      <ul className="rewind-file-list">
        {props.files.map((file) => {
          const lost = file.state === "unavailable";
          const extra = note(file);

          return (
            <li key={file.path} className="rewind-file" data-state={file.state}>
              <label>
                <input
                  type="checkbox"
                  checked={!lost && !props.unticked.has(file.path)}
                  disabled={lost || props.disabled}
                  onChange={() => props.onToggle(file.path)}
                />
                <span className="rewind-file-path">{file.path}</span>
              </label>
              <span className="rewind-file-action">{ACTION_TEXT[file.action]}</span>
              {extra !== null && <span className="rewind-file-note">{extra}</span>}
            </li>
          );
        })}
      </ul>
      {props.skipped.length > 0 && (
        <p className="rewind-files-note">
          {props.skipped.length === 1 ? "1 file was" : `${props.skipped.length} files were`} too big
          to save and cannot come back.
        </p>
      )}
    </section>
  );
}

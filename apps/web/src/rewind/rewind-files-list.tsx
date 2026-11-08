import type { ReactElement } from "react";

import type { RestoreFile } from "../contract/transfer/checkpoint-contract.ts";

const ACTION_TEXT: Record<RestoreFile["action"], string> = {
  write: "Put back",
  delete: "Remove",
};

const UNAVAILABLE_TEXT = {
  not_saved: "Not saved when the turn began",
  content_pruned: "Saved copy was removed",
  unreadable: "Can't be read safely now",
} as const;

function note(file: RestoreFile): string | null {
  if (file.state === "changed_since") {
    return "Changed since the agent's last turn";
  }

  if (file.state !== "unavailable") {
    return null;
  }

  return file.reason === undefined ? "No longer saved" : UNAVAILABLE_TEXT[file.reason];
}

/* saved files start ticked; undo is the default */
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
        A safety snapshot is taken first, so the files can come back with Undo. Only content and
        mode are restored, not owner or access lists.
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

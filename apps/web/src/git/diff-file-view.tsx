import { useMemo, type ReactElement } from "react";

import type { DiffFile } from "../contract/git-contract.ts";
import { CaretIcon } from "../art/icon.tsx";
import { patchLines } from "./diff-patch.ts";
import { patchNote } from "./diff-summary.ts";

const STATUS_MARK: Record<DiffFile["status"], string> = {
  added: "A",
  modified: "M",
  deleted: "D",
  renamed: "R",
};

/* text nodes only; patches are never parsed as HTML */
function PatchView(props: { text: string }): ReactElement {
  const lines = useMemo(() => patchLines(props.text), [props.text]);

  return (
    <div className="diff-patch" role="table" aria-label="Patch">
      {lines.map((line, index) => (
        <div key={index} className={`diff-line diff-line-${line.kind}`} role="row">
          <span className="diff-no tabular" role="cell">
            {line.oldNo ?? ""}
          </span>
          <span className="diff-no tabular" role="cell">
            {line.newNo ?? ""}
          </span>
          <span className="diff-text" role="cell">
            {line.kind === "add" && <span className="visually-hidden">added: </span>}
            {line.kind === "del" && <span className="visually-hidden">removed: </span>}
            {line.text}
          </span>
        </div>
      ))}
    </div>
  );
}

export function DiffFileView(props: {
  file: DiffFile;
  open: boolean;
  onToggle(open: boolean): void;
}): ReactElement {
  const { file } = props;
  const note = patchNote(file.patch);

  return (
    <section className="diff-file" id={`diff-${file.path}`}>
      <button
        type="button"
        className="diff-file-head"
        aria-expanded={props.open}
        onClick={() => props.onToggle(!props.open)}
      >
        <span className="diff-caret">
          <CaretIcon />
        </span>
        <span className={`diff-status diff-status-${file.status}`} title={file.status}>
          {STATUS_MARK[file.status]}
        </span>
        <span className="diff-path">
          {file.old_path && <span className="muted">{file.old_path} → </span>}
          {file.path}
        </span>
        {file.additions !== null && (
          <span className="diff-counts tabular">
            <span className="diff-add">+{file.additions}</span>
            <span className="diff-del">−{file.deletions ?? 0}</span>
          </span>
        )}
      </button>
      {props.open && note !== null && <p className="diff-note">{note}</p>}
      {props.open && file.patch.kind === "text" && <PatchView text={file.patch.text} />}
    </section>
  );
}

import { Fragment, use, useEffect, useMemo, type ReactElement, type ReactNode } from "react";

import type { DiffFile } from "../contract/git/git-contract.ts";
import { CaretIcon } from "../art/icon.tsx";
import { FileLink } from "../file-links/file-link.tsx";
import { resolveFileRef, type FileRef } from "../file-links/file-link-scan.ts";
import { FileLinksContext } from "../file-links/file-links-context.ts";
import { useLineComment } from "./diff-line-comment.tsx";
import { patchLines } from "./diff-patch.ts";
import { patchNote } from "./diff-summary.ts";

const STATUS_MARK: Record<DiffFile["status"], string> = {
  added: "A",
  modified: "M",
  deleted: "D",
  renamed: "R",
};

/* a listed file only; the list is the chat's own */
function useDiffFileRef(path: string): FileRef | null {
  const links = use(FileLinksContext);
  const index = links?.index ?? null;

  useEffect(() => links?.want(), [links]);

  return useMemo(() => (index === null ? null : resolveFileRef(path, index)), [index, path]);
}

/* text nodes only; patches are never parsed as HTML */
function PatchView(props: {
  text: string;
  file: FileRef | null;
  path: string;
  annotate?: (index: number) => ReactNode;
}): ReactElement {
  const lines = useMemo(() => patchLines(props.text), [props.text]);
  const comment = useLineComment(props.path, lines);

  return (
    <div className="diff-patch" role="table" aria-label="Patch">
      {lines.map((line, index) => (
        <Fragment key={index}>
          <div
            className={`diff-line diff-line-${line.kind}${comment.covers(index) ? " diff-line-picked" : ""}${comment.marked?.(index) ? " diff-line-pending" : ""}`}
            role="row"
            {...comment.rowProps?.(index)}
          >
            {comment.enabled && (
              <span className="diff-comment-cell" role="cell">
                {line.kind !== "hunk" && line.kind !== "meta" && (
                  <button
                    type="button"
                    className="diff-comment-add"
                    aria-label={`Comment on line ${line.newNo ?? line.oldNo}`}
                    onClick={() => comment.pick(index)}
                  >
                    +
                  </button>
                )}
              </span>
            )}
            <span className="diff-no tabular" role="cell">
              {line.oldNo ?? ""}
            </span>
            <span className="diff-no tabular" role="cell">
              {props.file && line.newNo !== null ? (
                <FileLink fileRef={{ ...props.file, line: line.newNo }} className="diff-no-link">
                  {line.newNo}
                </FileLink>
              ) : (
                (line.newNo ?? "")
              )}
            </span>
            <span className="diff-text" role="cell">
              {line.kind === "add" && <span className="visually-hidden">added: </span>}
              {line.kind === "del" && <span className="visually-hidden">removed: </span>}
              {line.text}
            </span>
          </div>
          {comment.box(index)}
          {props.annotate?.(index)}
        </Fragment>
      ))}
    </div>
  );
}

export function DiffFileView(props: {
  file: DiffFile;
  open: boolean;
  onToggle(open: boolean): void;
  /* shown under the bar in place of a patch still on its way */
  status?: ReactNode;
  /* read-only notes under a patch line, and notes above the patch */
  annotate?: (index: number) => ReactNode;
  top?: ReactNode;
}): ReactElement {
  const { file } = props;
  const note = patchNote(file.patch);
  const ref = useDiffFileRef(file.path);

  return (
    <section className="diff-file" id={`diff-${file.path}`}>
      <div className="diff-file-bar">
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
        {ref && (
          <FileLink fileRef={ref} className="diff-file-open">
            Open
          </FileLink>
        )}
      </div>
      {props.open && note !== null && <p className="diff-note">{note}</p>}
      {props.open && props.status}
      {props.open && props.top}
      {props.open && file.patch.kind === "text" && (
        <PatchView text={file.patch.text} file={ref} path={file.path} annotate={props.annotate} />
      )}
    </section>
  );
}

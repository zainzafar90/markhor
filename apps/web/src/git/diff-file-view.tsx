import { use, useEffect, useMemo, type ReactElement, type ReactNode } from "react";

import type { DiffFile } from "../contract/git/git-contract.ts";
import { CaretIcon } from "../art/icon.tsx";
import { FileLink } from "../file-links/file-link.tsx";
import { resolveFileRef, type FileRef } from "../file-links/file-link-scan.ts";
import { FileLinksContext } from "../file-links/file-links-context.ts";
import {
  CopyPathButton,
  OpenInEditorButton,
  ViewedToggle,
  type Viewed,
} from "./diff-view/diff-file-actions.tsx";

import { MiddlePath } from "./diff-view/diff-path.tsx";
import { DiffFileMenu } from "./diff-view/menu/diff-file-menu.tsx";
import { PatchView } from "./diff-view/diff-patch-view.tsx";
import { patchNote } from "./diff-summary.ts";

const STATUS_MARK: Record<DiffFile["status"], string> = {
  added: "A",
  modified: "M",
  deleted: "D",
  renamed: "R",
};

/* only files in the chat's own list */
function useDiffFileRef(path: string): FileRef | null {
  const links = use(FileLinksContext);
  const index = links?.index ?? null;

  useEffect(() => links?.want(), [links]);

  return useMemo(() => (index === null ? null : resolveFileRef(path, index)), [index, path]);
}

export function DiffFileView(props: {
  file: DiffFile;
  open: boolean;
  onToggle(open: boolean): void;
  /* stands in for a patch still loading */
  status?: ReactNode;
  annotate?: (index: number) => ReactNode;
  top?: ReactNode;
  viewed?: Viewed;
}): ReactElement {
  const { file } = props;
  const note = patchNote(file.patch);
  const ref = useDiffFileRef(file.path);

  return (
    <section className="diff-file" id={`diff-${file.path}`}>
      <DiffFileMenu
        className="diff-file-bar"
        path={file.path}
        fileRef={ref}
        deleted={file.status === "deleted"}
        viewed={props.viewed}
      >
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
          <span className="diff-path" title={file.path}>
            {file.old_path && <span className="muted">{file.old_path} → </span>}
            <MiddlePath path={file.path} />
          </span>
          {file.additions !== null && (
            <span className="diff-counts tabular">
              <span className="diff-add">+{file.additions}</span>
              <span className="diff-del">−{file.deletions ?? 0}</span>
            </span>
          )}
        </button>
        {props.viewed && <ViewedToggle viewed={props.viewed} path={file.path} />}
        <CopyPathButton path={file.path} />
        {ref && (
          <FileLink fileRef={ref} className="diff-file-open">
            Open
          </FileLink>
        )}
        {ref && file.status !== "deleted" && <OpenInEditorButton fileRef={ref} />}
      </DiffFileMenu>
      {props.open && note !== null && <p className="diff-note">{note}</p>}
      {props.open && props.status}
      {props.open && props.top}
      {props.open && file.patch.kind === "text" && (
        <PatchView text={file.patch.text} file={ref} path={file.path} annotate={props.annotate} />
      )}
    </section>
  );
}

import { Fragment, useState, type ReactElement } from "react";

import { useProgressiveCount } from "./diff-progressive.ts";

const FILES_PER_FRAME = 5;

export type FileView = { open: boolean; onToggle(open: boolean): void };

/* shared by both scopes; remount to reset open */
export function DiffFileList<F extends { path: string }>(props: {
  files: readonly F[];
  initialOpen(files: readonly F[]): Set<string>;
  renderFile(file: F, view: FileView): ReactElement;
}): ReactElement {
  const { files } = props;
  const mounted = useProgressiveCount(files.length, FILES_PER_FRAME);
  const [open, setOpen] = useState(() => props.initialOpen(files));

  function toggle(path: string, next: boolean): void {
    setOpen((current) => {
      const copy = new Set(current);

      if (next) {
        copy.add(path);
      } else {
        copy.delete(path);
      }

      return copy;
    });
  }

  return (
    <>
      <nav className="diff-files" aria-label="Changed files">
        {files.map((file) => (
          <a
            key={file.path}
            href={`#diff-${file.path}`}
            className="diff-files-link"
            onClick={() => toggle(file.path, true)}
          >
            {file.path}
          </a>
        ))}
      </nav>
      {files.slice(0, mounted).map((file) => (
        <Fragment key={file.path}>
          {props.renderFile(file, {
            open: open.has(file.path),
            onToggle: (next) => toggle(file.path, next),
          })}
        </Fragment>
      ))}
    </>
  );
}

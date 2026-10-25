import { Fragment, useState, type ReactElement } from "react";

export type FileView = { open: boolean; onToggle(open: boolean): void };

/* the jump list and the open set both scopes share; remount to reset what is open */
export function DiffFileList<F extends { path: string }>(props: {
  files: readonly F[];
  initialOpen(files: readonly F[]): Set<string>;
  renderFile(file: F, view: FileView): ReactElement;
}): ReactElement {
  const { files } = props;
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
      {files.map((file) => (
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

import { useState, type ReactElement } from "react";

import type { DiffFile } from "../contract/git-contract.ts";
import { DiffFileView } from "./diff-file-view.tsx";
import { openAtFirst } from "./diff-summary.ts";

/* the file list and patches both scopes share; remount to reset what is open */
export function DiffFiles(props: { files: readonly DiffFile[] }): ReactElement {
  const { files } = props;
  const [open, setOpen] = useState(() => openAtFirst(files));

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
        <DiffFileView
          key={file.path}
          file={file}
          open={open.has(file.path)}
          onToggle={(next) => toggle(file.path, next)}
        />
      ))}
    </>
  );
}

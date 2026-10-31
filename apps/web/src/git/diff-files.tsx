import type { ReactElement } from "react";

import type { DiffFile } from "../contract/git/git-contract.ts";
import { DiffFileList } from "./diff-file-list.tsx";
import { DiffFileView } from "./diff-file-view.tsx";
import { openAtFirst } from "./diff-summary.ts";

/* the chat diff: patches arrive with the list */
export function DiffFiles(props: { files: readonly DiffFile[] }): ReactElement {
  return (
    <DiffFileList
      files={props.files}
      initialOpen={openAtFirst}
      renderFile={(file, view) => (
        <DiffFileView file={file} open={view.open} onToggle={view.onToggle} />
      )}
    />
  );
}

import type { ReactElement } from "react";

import type { DiffFile } from "../contract/git/git-contract.ts";
import { DiffFileList } from "./diff-file-list.tsx";
import { DiffFileView } from "./diff-file-view.tsx";
import { openAtFirst } from "./diff-summary.ts";
import { useDiffViewed } from "./diff-view/viewed/use-diff-viewed.ts";

/* the chat diff: patches arrive with the list */
export function DiffFiles(props: {
  conversationId: string;
  files: readonly DiffFile[];
  revision: number;
  target?: string | undefined;
}): ReactElement {
  const viewed = useDiffViewed(props.conversationId, props.files, props.revision);

  return (
    <DiffFileList
      files={props.files}
      target={props.target}
      initialOpen={openAtFirst}
      viewed={{ viewed: viewed.count, total: props.files.length }}
      renderFile={(file, view) => (
        <DiffFileView
          file={file}
          open={view.open}
          onToggle={view.onToggle}
          viewed={{
            on: viewed.isViewed(file),
            onChange: (on) => {
              viewed.mark(file, on);

              if (on) {
                view.onToggle(false);
              }
            },
          }}
        />
      )}
    />
  );
}

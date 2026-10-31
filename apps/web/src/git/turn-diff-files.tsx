import type { ReactElement } from "react";

import type { TurnDiffReply } from "../contract/git/turn-diff-contract.ts";
import type { TurnFile } from "../contract/git/turn-patch-contract.ts";
import { DiffFileList } from "./diff-file-list.tsx";
import { openAtFirstCounts } from "./diff-summary.ts";
import { TurnFileView } from "./turn-file-view.tsx";

/* the list arrives alone; each file fetches its own patch */
export function TurnDiffFiles(props: { diff: TurnDiffReply }): ReactElement {
  const { diff } = props;
  const span = { runId: diff.from_run_id, until: diff.until, tree: diff.tree };

  return (
    <DiffFileList<TurnFile>
      files={diff.files}
      initialOpen={openAtFirstCounts}
      renderFile={(file, view) => <TurnFileView span={span} file={file} view={view} />}
    />
  );
}

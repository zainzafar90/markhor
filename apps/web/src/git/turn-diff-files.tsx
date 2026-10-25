import type { ReactElement } from "react";

import type { TurnDiffReply } from "../contract/turn-diff-contract.ts";
import type { TurnFile } from "../contract/turn-patch-contract.ts";
import { DiffFileList } from "./diff-file-list.tsx";
import { openAtFirstCounts } from "./diff-summary.ts";
import { TurnFileView } from "./turn-file-view.tsx";

/* the list arrives alone; each file fetches its own patch */
export function TurnDiffFiles(props: {
  conversationId: string;
  envLabel: string;
  diff: TurnDiffReply;
}): ReactElement {
  const { diff } = props;
  const span = { runId: diff.from_run_id, until: diff.until, tree: diff.tree };

  return (
    <DiffFileList<TurnFile>
      files={diff.files}
      initialOpen={openAtFirstCounts}
      renderFile={(file, view) => (
        <TurnFileView
          conversationId={props.conversationId}
          envLabel={props.envLabel}
          span={span}
          file={file}
          view={view}
        />
      )}
    />
  );
}

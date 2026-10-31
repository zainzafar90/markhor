import type { ReactElement } from "react";

import type { DiffReply } from "../contract/git/git-contract.ts";
import { diffTotals } from "./diff-summary.ts";

export function DiffCounts(props: { diff: Pick<DiffReply, "files"> }): ReactElement {
  const totals = diffTotals(props.diff.files);

  return (
    <span className="diff-counts tabular">
      <span className="diff-add">+{totals.additions}</span>
      <span className="diff-del">−{totals.deletions}</span>
      <span className="muted">
        {totals.files} {totals.files === 1 ? "file" : "files"}
      </span>
    </span>
  );
}

import type { ReactElement } from "react";

import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { branchChipLabel, type BranchChipParts } from "../../worktrees/chip/branch-chip-model.ts";
import { DeckProjectIcon } from "../card/deck-project-icon.tsx";

/* project and branch; time follows */
export function DeckCardPlace(props: {
  row: ChatRow;
  branch: BranchChipParts | null;
}): ReactElement {
  const { row, branch } = props;

  return (
    <>
      <DeckProjectIcon projectId={row.projectId} name={row.projectName} />
      <span className="deck-project">{row.projectName ?? "No project"}</span>
      {branch && (
        <span className="deck-branch" title={branchChipLabel(branch)}>
          {branch.branch}
          {branch.dirty && <span className="deck-branch-dot" aria-label="uncommitted changes" />}
          {branch.pr !== null && ` #${branch.pr}`}
        </span>
      )}
      <span className="deck-meta-fill" />
    </>
  );
}

import type { ReactElement } from "react";

import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";
import { Segmented } from "../ui/segmented.tsx";
import { WORKTREE_SORTS, type WorktreeSort } from "./worktree-sort.ts";
import { totalSizeLabel } from "./worktree-size.ts";
import "./worktrees.css";

const SORT_OPTIONS = WORKTREE_SORTS.map((value) => ({
  value,
  label: value === "newest" ? "Newest" : "Largest",
}));

export function WorktreesToolbar(props: {
  worktrees: readonly WorktreeStatus[];
  sort: WorktreeSort;
  onSort(sort: WorktreeSort): void;
  onCleanup(): void;
  onOpenSettings(): void;
}): ReactElement {
  const total = totalSizeLabel(props.worktrees);

  return (
    <div className="wt-toolbar">
      <p className="wt-total tabular">
        {props.worktrees.length} worktree{props.worktrees.length === 1 ? "" : "s"}
        {total !== null && ` · ${total} on disk`}
      </p>
      <Segmented
        label="Sort worktrees"
        options={SORT_OPTIONS}
        value={props.sort}
        onChange={props.onSort}
      />
      <button type="button" className="button small" onClick={props.onCleanup}>
        Clean up…
      </button>
      <button type="button" className="button small quiet" onClick={props.onOpenSettings}>
        Settings
      </button>
    </div>
  );
}

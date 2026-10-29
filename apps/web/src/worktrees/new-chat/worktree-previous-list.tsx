import type { ReactElement } from "react";

import { BranchIcon } from "../../art/icon.tsx";
import type { ReuseRow } from "./worktree-reuse-model.ts";
import "./worktree-new-chat.css";

function ReuseOption(props: {
  row: ReuseRow;
  picked: boolean;
  onPick(id: string | null): void;
}): ReactElement {
  const { row } = props;
  const disabled = row.busy !== null;

  return (
    <button
      type="button"
      role="radio"
      aria-checked={props.picked}
      aria-disabled={disabled}
      className="reuse-row"
      title={row.busy ?? undefined}
      onClick={() => {
        if (!disabled) {
          props.onPick(props.picked ? null : row.id);
        }
      }}
    >
      <BranchIcon size={13} />
      <span className="reuse-text">
        <span className="reuse-branch">{row.branch}</span>
        <span className="reuse-sub">{row.busy ?? `${row.title} · from ${row.base}`}</span>
      </span>
    </button>
  );
}

/* picking one continues in it; picking it again starts fresh */
export function PreviousWorktrees(props: {
  rows: readonly ReuseRow[];
  value: string | null;
  onChange(id: string | null): void;
}): ReactElement | null {
  if (props.rows.length === 0) {
    return null;
  }

  return (
    <div className="form-field">
      <span className="label">Previous worktree</span>
      <div role="radiogroup" aria-label="Previous worktree" className="reuse-list">
        {props.rows.map((row) => (
          <ReuseOption
            key={row.id}
            row={row}
            picked={row.id === props.value}
            onPick={props.onChange}
          />
        ))}
      </div>
    </div>
  );
}

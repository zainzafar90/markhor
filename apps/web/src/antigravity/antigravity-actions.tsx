import type { ReactElement } from "react";

import type { AntigravityRow } from "./antigravity-model.ts";
import type { AntigravityControl } from "./use-antigravity.ts";

export function AntigravityAction(props: {
  row: AntigravityRow;
  control: AntigravityControl;
}): ReactElement | null {
  const { row, control } = props;

  if (row.action === "none") {
    return null;
  }

  return (
    <button
      type="button"
      className="button small"
      disabled={control.working}
      onClick={() => control.run(row.action)}
    >
      {row.actionLabel}
    </button>
  );
}

import type { ReactElement } from "react";

import type { AntigravityRow } from "./antigravity-model.ts";
import type { AntigravityControl } from "./use-antigravity.ts";

const PRIMARY = ["install", "sign-in"];

/* one button for the one next step, plus any failure in words */
export function AntigravityAction(props: {
  row: AntigravityRow;
  control: AntigravityControl;
}): ReactElement | null {
  const { row, control } = props;

  if (row.action === "none") {
    return null;
  }

  const primary = PRIMARY.includes(row.action) ? " primary" : "";

  return (
    <>
      <button
        type="button"
        className={`button small${primary}`}
        disabled={control.working}
        onClick={() => control.run(row.action)}
      >
        {row.actionLabel}
      </button>
      {control.problem !== null && (
        <p className="form-error" role="alert">
          {control.problem}
        </p>
      )}
    </>
  );
}

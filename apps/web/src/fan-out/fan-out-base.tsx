import type { ReactElement } from "react";

import { BasePicker } from "../worktrees/new-chat/base-picker.tsx";
import type { FanOutBase } from "./use-fan-out-base.ts";

export function FanOutBaseField(props: { base: FanOutBase }): ReactElement | null {
  const { base } = props;

  if (base.list !== undefined) {
    return <BasePicker list={base.list} value={base.value} onChange={base.choose} />;
  }

  if (base.error !== null) {
    return (
      <p className="form-hint" role="status">
        Branches didn't load ({base.error}). Each agent starts from the checked-out branch.
      </p>
    );
  }

  return base.loading ? <p className="form-hint">Reading branches…</p> : null;
}

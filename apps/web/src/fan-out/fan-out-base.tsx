import type { ReactElement } from "react";

import { BasePicker } from "../worktrees/new-chat/base-picker.tsx";
import type { FanOutBase } from "./use-fan-out-base.ts";

export function FanOutBaseField(props: { base: FanOutBase }): ReactElement {
  const { base } = props;

  return (
    <>
      {base.list !== undefined && (
        <BasePicker
          list={base.list}
          value={base.value}
          label="New agents start from"
          onChange={base.choose}
        />
      )}
      {base.source !== null && <p className="form-hint">This chat stays on {base.source}.</p>}
      {base.notice !== null && (
        <p className="form-hint" role="status">
          {base.notice}
        </p>
      )}
      {base.blocked !== null && (
        <p className="form-hint" role="status">
          {base.blocked}
        </p>
      )}
    </>
  );
}

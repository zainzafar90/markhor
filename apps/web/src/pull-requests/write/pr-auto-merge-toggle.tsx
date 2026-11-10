import type { ReactElement } from "react";

import { usePrScope } from "../pane/pr-scope.ts";
import { autoMergeWrite } from "./pr-comment-edit-model.ts";
import { usePrWriter } from "./pr-write-state.ts";

export function PrAutoMergeToggle(): ReactElement {
  const scope = usePrScope();
  const writer = usePrWriter();
  const sending = writer.state.kind === "sending";
  const on = scope.detail.header.auto_merge;
  const label = on ? "Cancel auto-merge" : "Auto-merge";

  return (
    <>
      <button
        type="button"
        className="button small"
        disabled={sending || !scope.online}
        title={on ? "Stop merging when the checks pass" : "Merge when the checks pass"}
        onClick={() => void writer.send(autoMergeWrite(!on), scope.head)}
      >
        {sending ? "Working…" : label}
      </button>
      <div className="pr-failure-slot">
        {writer.state.kind === "failed" && (
          <p className="pr-failure" role="alert">
            {writer.state.message}
          </p>
        )}
      </div>
    </>
  );
}

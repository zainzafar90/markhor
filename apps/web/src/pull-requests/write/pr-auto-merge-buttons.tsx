import type { ReactElement } from "react";

import { usePrScope } from "../pane/pr-scope.ts";
import { autoMergeWrite } from "./pr-comment-edit-model.ts";
import { usePrWriter } from "./pr-write-state.ts";

/* header lacks the state; both stay */
export function PrAutoMergeButtons(): ReactElement {
  const scope = usePrScope();
  const writer = usePrWriter();
  const sending = writer.state.kind === "sending";
  const locked = sending || !scope.online;

  return (
    <div className="pr-auto-merge">
      <button
        type="button"
        className="button small"
        disabled={locked}
        title="Merge when the checks pass"
        onClick={() => void writer.send(autoMergeWrite(true), scope.head)}
      >
        {sending ? "Working…" : "Auto-merge"}
      </button>
      <button
        type="button"
        className="button small"
        disabled={locked}
        onClick={() => void writer.send(autoMergeWrite(false), scope.head)}
      >
        Cancel auto-merge
      </button>
      {writer.state.kind === "done" && (
        <span className="panel-muted" role="status">
          Sent to GitHub.
        </span>
      )}
      {writer.state.kind === "failed" && (
        <p className="pr-failure" role="alert">
          {writer.state.message}
        </p>
      )}
    </div>
  );
}

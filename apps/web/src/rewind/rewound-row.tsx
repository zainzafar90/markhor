import type { ReactElement } from "react";

import type { RewoundSpan } from "../transcript/fold/transcript-rewound.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { turnCount } from "./rewind-choices.ts";
import { useRewindState, useUndoRewind } from "./use-rewind-state.ts";
import "../styles/rewind.css";

/* one row where the folded turns were; Show reads them again */
export function RewoundRow(props: {
  store: TranscriptStore;
  span: RewoundSpan;
  open: boolean;
  onToggle(spanKey: string): void;
}): ReactElement {
  const { span, open } = props;
  const state = useRewindState(props.store.conversationId);
  const undo = useUndoRewind(props.store.conversationId);
  const undoable = state?.undoable === true && state.rewind_id === span.rewindId;

  return (
    <div className="rewound-row" data-open={open || undefined}>
      <span className="rewound-label">{turnCount(span.turns)} rewound</span>
      <span aria-hidden="true">·</span>
      <button
        type="button"
        className="link-button"
        aria-expanded={open}
        onClick={() => props.onToggle(span.key)}
      >
        {open ? "Hide" : "Show"}
      </button>
      {undoable && (
        <>
          <span aria-hidden="true">·</span>
          <button
            type="button"
            className="link-button"
            aria-disabled={undo.blocked !== null || undefined}
            aria-busy={undo.action.kind === "working" || undefined}
            title={undo.blocked ?? "Bring the turns back"}
            onClick={() => {
              if (undo.blocked === null && undo.action.kind !== "working") {
                undo.undo(span.rewindId);
              }
            }}
          >
            Undo rewind
          </button>
        </>
      )}
      {undo.action.kind === "failed" && (
        <span className="message-error" role="alert">
          {undo.action.message}
        </span>
      )}
    </div>
  );
}

import { useState, type ReactElement } from "react";

import type { HandoffChipState } from "./use-handoff-chip.ts";
import { HandoffBriefView } from "./handoff-brief-view.tsx";
import "../styles/handoff.css";

export function HandoffChip(props: { chip: HandoffChipState }): ReactElement | null {
  const [open, setOpen] = useState(false);
  const { view } = props.chip;

  if (view === null) {
    return null;
  }

  return (
    <div className="handoff-chip" data-state={view.kind} role="status">
      <span className="handoff-chip-label">{view.label}</span>
      {view.kind === "brief" && (
        <button type="button" className="link-button" onClick={() => setOpen(true)}>
          View
        </button>
      )}
      {view.kind === "refused" && (
        <span className="handoff-chip-problem" role="alert">
          {view.refusal}
        </span>
      )}
      {view.kind === "failed" && (
        <span className="handoff-chip-problem" role="alert">
          {view.message}{" "}
          <button type="button" className="link-button" onClick={props.chip.retry}>
            Try again
          </button>
        </span>
      )}
      {open && view.kind === "brief" && (
        <HandoffBriefView
          source={{ kind: "text", text: view.text }}
          omitted={view.omitted}
          onClose={() => setOpen(false)}
        />
      )}
    </div>
  );
}

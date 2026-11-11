import type { ReactElement } from "react";

import type { RowSignal } from "./sidebar-row-signal.ts";

export function ConversationRowSignal(props: { signal: RowSignal }): ReactElement | null {
  const { signal } = props;

  switch (signal.kind) {
    case "running": {
      return (
        <span className="row-running" title="Running">
          <span className="visually-hidden">, Running</span>
        </span>
      );
    }
    case "attention": {
      return (
        <span className="row-word row-word-attention" title={signal.label}>
          <span aria-hidden="true">{signal.short}</span>
          <span className="visually-hidden">, {signal.label}</span>
        </span>
      );
    }
    case "note": {
      return (
        <span
          className={
            signal.tone === "danger" ? "row-word row-note row-word-danger" : "row-word row-note"
          }
        >
          {signal.label}
        </span>
      );
    }
    case "none": {
      return null;
    }
  }
}

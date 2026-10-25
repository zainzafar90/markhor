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
      return <span className="badge badge-amber">{signal.label}</span>;
    }
    case "note": {
      return (
        <span className={signal.tone === "danger" ? "badge badge-red" : "badge"}>
          {signal.label}
        </span>
      );
    }
    case "none": {
      return null;
    }
  }
}

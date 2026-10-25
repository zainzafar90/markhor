import type { ReactElement } from "react";

import { exactTime, relativeTime } from "./relative-time.ts";
import type { RowSignal } from "./sidebar-row-signal.ts";

export function ConversationRowSignal(props: {
  signal: RowSignal;
  now: number;
}): ReactElement | null {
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
    case "time": {
      const label = relativeTime(signal.at, props.now);

      if (label === null) {
        return null;
      }

      return (
        <time className="row-time tabular" dateTime={signal.at} title={exactTime(signal.at)}>
          {label}
        </time>
      );
    }
    case "none": {
      return null;
    }
  }
}

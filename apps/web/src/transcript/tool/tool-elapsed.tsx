import { useState, useSyncExternalStore, type ReactElement } from "react";

import { runningText, toolStartClock } from "./tool-elapsed.ts";
import { toolTicker } from "./tool-elapsed-ticker.ts";

/* only mounted while the tool runs */
export function ToolElapsed(props: { rowKey: string }): ReactElement {
  const [startedAt] = useState(() => toolStartClock.begin(props.rowKey, Date.now()));

  const now = useSyncExternalStore(toolTicker.subscribe, toolTicker.snapshot);

  return (
    <span className="tool-elapsed" aria-hidden="true">
      {runningText(startedAt, now)}
    </span>
  );
}

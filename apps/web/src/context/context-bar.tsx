import type { ReactElement } from "react";

import type { ContextMeter } from "./context-meter-model.ts";
import "../styles/context.css";

/* decorative; the text next to it carries the value */
export function ContextBar(props: { meter: ContextMeter }): ReactElement {
  const { meter } = props;
  const percent = meter.kind === "filled" ? meter.percent : 0;
  const level = meter.kind === "filled" ? meter.level : "unknown";

  return (
    <span className="context-bar" data-level={level} aria-hidden="true">
      <span className="context-bar-fill" style={{ width: `${percent}%` }} />
    </span>
  );
}

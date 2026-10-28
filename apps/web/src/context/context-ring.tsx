import type { ReactElement } from "react";

import type { ContextMeter } from "./context-meter-model.ts";

const CIRCUMFERENCE = 39.27;

/* decorative; the text next to it carries the value */
export function ContextRing(props: { meter: ContextMeter }): ReactElement {
  const { meter } = props;
  const percent = meter.kind === "filled" ? meter.percent : 0;
  const level = meter.kind === "filled" ? meter.level : "unknown";

  return (
    <svg
      className="context-ring"
      data-level={level}
      viewBox="0 0 16 16"
      width="14"
      height="14"
      aria-hidden="true"
    >
      <circle className="context-ring-track" cx="8" cy="8" r="6.25" />
      <circle
        className="context-ring-arc"
        cx="8"
        cy="8"
        r="6.25"
        strokeDasharray={`${(percent / 100) * CIRCUMFERENCE} ${CIRCUMFERENCE}`}
        transform="rotate(-90 8 8)"
      />
    </svg>
  );
}

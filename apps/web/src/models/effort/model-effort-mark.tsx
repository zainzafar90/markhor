import type { ReactElement } from "react";

import { effortDisplaySetting, litBars } from "../../feel/effort/feel-effort-display.ts";
import { EffortGauge } from "../model-effort-gauge.tsx";

/* level of five; 0: agent default */
export function EffortMark(props: { level: number; text: string | null }): ReactElement | null {
  const display = effortDisplaySetting.use();

  if (display === "label") {
    return props.text ? <span className="effort-label">{props.text}</span> : null;
  }

  if (display === "bars") {
    const lit = litBars(props.level);

    return (
      <span className="effort-bars" aria-hidden="true">
        {[1, 2, 3, 4, 5].map((bar) => (
          <i key={bar} data-lit={bar <= lit || undefined} style={{ height: 3 + bar * 2 }} />
        ))}
      </span>
    );
  }

  return <EffortGauge level={props.level} />;
}

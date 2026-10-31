import type { ReactElement } from "react";

const HEIGHTS = [3, 5, 7, 9, 11];

/* signal bars for the trigger */
export function EffortBars(props: { lit: number }): ReactElement {
  return (
    <svg className="effort-bars" viewBox="0 0 14 12" width="14" height="12" aria-hidden="true">
      {HEIGHTS.map((height, index) => (
        <rect
          key={height}
          x={index * 3}
          y={12 - height}
          width="2"
          height={height}
          rx="0.5"
          opacity={index < props.lit ? 1 : 0.25}
        />
      ))}
    </svg>
  );
}

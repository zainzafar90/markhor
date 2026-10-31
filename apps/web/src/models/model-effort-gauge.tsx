import type { ReactElement } from "react";

const SWEEP = 240;
const START = -120;

/* level of five; needle sweeps with arc; 0: the agent's default, unknown */
export function EffortGauge(props: { level: number }): ReactElement {
  const share = props.level / 5;

  return (
    <svg
      key={props.level}
      className="effort-gauge"
      data-max={props.level === 5 || undefined}
      viewBox="0 0 16 16"
      width="16"
      height="16"
      aria-hidden="true"
    >
      <path className="effort-gauge-track" d="M3.4 12.6a6.5 6.5 0 1 1 9.2 0" pathLength={1} />
      {props.level > 0 && (
        <>
          <path
            className="effort-gauge-lit"
            d="M3.4 12.6a6.5 6.5 0 1 1 9.2 0"
            pathLength={1}
            strokeDasharray={`${share} 1`}
          />
          <g transform={`rotate(${START + SWEEP * share} 8 8)`}>
            <path className="effort-gauge-needle" d="M8 8V4.2" />
          </g>
        </>
      )}
      <circle className="effort-gauge-hub" cx="8" cy="8" r="1.3" />
    </svg>
  );
}

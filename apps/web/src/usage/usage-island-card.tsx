import type { ReactElement } from "react";

import type { ContextMeter } from "../context/context-meter-model.ts";
import {
  resetShort,
  updatedText,
  type IslandLimit,
  type IslandView,
} from "./usage-island-model.ts";

export function IslandBar(props: { percent: number; level: IslandLimit["level"] }): ReactElement {
  return (
    <span className="island-bar" data-level={props.level} aria-hidden="true">
      <span className="island-bar-fill" style={{ width: `${props.percent}%` }} />
    </span>
  );
}

function LimitRow(props: { limit: IslandLimit }): ReactElement {
  const { limit } = props;

  return (
    <li className="island-row">
      <span className="island-row-label">{limit.label}</span>
      <IslandBar percent={limit.percent} level={limit.level} />
      <span className="island-mono">{limit.percent}%</span>
      <span className="island-mono island-faint">{resetShort(limit.reset)}</span>
    </li>
  );
}

function ContextRow(props: { meter: ContextMeter }): ReactElement | null {
  const { meter } = props;

  if (meter.kind !== "filled") {
    return null;
  }

  return (
    <li className="island-row">
      <span className="island-row-label">This chat's context</span>
      <IslandBar percent={meter.percent} level={meter.level === "ok" ? "ok" : "warning"} />
      <span className="island-mono">{meter.percent}%</span>
      <span />
    </li>
  );
}

export function IslandCard(props: {
  view: IslandView;
  meter: ContextMeter;
  now: number;
}): ReactElement {
  const { primary, others } = props.view;

  return (
    <div className="island-card">
      <p className="island-big">
        <span className="island-mono island-percent">{primary.percent}%</span>
        <span className="island-faint">of {primary.label} · resets in</span>
        <span className="island-mono island-percent island-reset">{resetShort(primary.reset)}</span>
      </p>
      <ul className="island-rows">
        {others.map((limit) => (
          <LimitRow key={limit.key} limit={limit} />
        ))}
        <ContextRow meter={props.meter} />
      </ul>
      <p className="island-foot">{updatedText(props.view.observedAt, props.now)}</p>
    </div>
  );
}

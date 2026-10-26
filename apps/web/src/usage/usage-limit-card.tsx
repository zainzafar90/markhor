import type { ReactElement } from "react";

import { exactTime, relativeTime } from "../conversations/relative-time.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import type { AgentLimitsView, WindowView } from "./usage-limit-model.ts";

function ResetText(props: { window: WindowView }): ReactElement {
  const { reset } = props.window;

  if (reset.kind === "unknown") {
    return <span className="usage-reset">reset time unknown</span>;
  }

  if (reset.kind === "passed") {
    return (
      <time className="usage-reset" dateTime={reset.iso}>
        reset {exactTime(reset.iso)} · awaiting a new reading
      </time>
    );
  }

  return (
    <time className="usage-reset" dateTime={reset.iso} title={exactTime(reset.iso)}>
      resets in {reset.text}
    </time>
  );
}

function LimitWindowRow(props: { window: WindowView }): ReactElement {
  const { window } = props;
  const stale = window.reset.kind === "passed";
  const percent = window.percent;

  return (
    <li className="usage-window" data-level={window.level} data-stale={stale}>
      <span className="usage-window-label">{window.label}</span>
      <span className="usage-window-value tabular">
        {percent === null ? "not reported" : `${percent}%`}
      </span>
      <div
        className="usage-meter"
        role="meter"
        aria-label={`${window.label} used`}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={percent ?? undefined}
        aria-valuetext={percent === null ? "not reported" : `${percent}% used`}
        data-unknown={percent === null}
      >
        <span className="usage-meter-fill" style={{ inlineSize: `${percent ?? 0}%` }} />
      </div>
      <ResetText window={window} />
    </li>
  );
}

function ObservedBody(props: {
  view: Extract<AgentLimitsView, { kind: "observed" }>;
}): ReactElement {
  if (props.view.windows.length === 0) {
    return <p className="usage-reason">The agent reported no limit windows.</p>;
  }

  return (
    <ul className="usage-windows">
      {props.view.windows.map((window) => (
        <LimitWindowRow key={window.id} window={window} />
      ))}
    </ul>
  );
}

export function UsageLimitCard(props: {
  view: AgentLimitsView;
  now: number;
  /* an account's card names the account */
  title?: string;
}): ReactElement {
  const { view } = props;
  const name = props.title ?? HARNESS_LABEL[view.harness];

  return (
    <li className="usage-card" aria-label={name}>
      <div className="usage-card-head">
        <span className="usage-agent">{name}</span>
        {view.kind === "observed" && view.plan !== null && (
          <span className="status-chip">{view.plan}</span>
        )}
        {view.kind !== "observed" && (
          <span className={`status-chip usage-chip-${view.kind}`}>{view.kind}</span>
        )}
        {view.kind === "observed" && (
          <time
            className="usage-seen tabular"
            dateTime={view.observedAt}
            title={exactTime(view.observedAt)}
          >
            seen {relativeTime(view.observedAt, props.now) ?? "at an unreadable time"}
          </time>
        )}
      </div>
      {view.kind === "observed" ? (
        <ObservedBody view={view} />
      ) : (
        <p className="usage-reason">{view.reason}</p>
      )}
    </li>
  );
}

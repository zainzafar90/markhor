import { useState, type ReactElement } from "react";

import { STATUS_WORD, type ChatStatus } from "./chat-status.ts";
import "./status-ring.css";

const PIE_LENGTH = 15.71;

/* null: working with no plan */
export type RingProgress = number | null;

function Glyph(props: { status: ChatStatus }): ReactElement | null {
  switch (props.status) {
    case "done": {
      return <path className="ring-cut" d="M5 8.3l2 2 4-4.4" />;
    }
    case "failed": {
      return <path className="ring-cut" d="M5.6 5.6l4.8 4.8M10.4 5.6l-4.8 4.8" />;
    }
    case "stopped": {
      return <path className="ring-cut" d="M5.2 8h5.6" />;
    }
    default: {
      return null;
    }
  }
}

function Shape(props: { status: ChatStatus; progress: RingProgress }): ReactElement {
  const { status, progress } = props;

  if (status === "working" && progress === null) {
    return <circle className="ring-spin" cx="8" cy="8" r="6.25" strokeDasharray="3 2.6" />;
  }

  if (status === "working") {
    const fraction = Math.min(Math.max(progress ?? 0, 0), 1);

    return (
      <>
        <circle cx="8" cy="8" r="6.25" />
        <circle
          className="ring-pie"
          cx="8"
          cy="8"
          r="2.5"
          strokeWidth="5"
          strokeDasharray={`${fraction * PIE_LENGTH} ${PIE_LENGTH}`}
          transform="rotate(-90 8 8)"
        />
      </>
    );
  }

  if (status === "needs_you") {
    return (
      <>
        <circle cx="8" cy="8" r="6.25" />
        <circle className="ring-dot" cx="8" cy="8" r="2.6" />
      </>
    );
  }

  if (status === "done" || status === "failed" || status === "stopped") {
    return (
      <>
        <circle className="ring-solid" cx="8" cy="8" r="7" />
        <Glyph status={status} />
      </>
    );
  }

  return <circle cx="8" cy="8" r="6.25" />;
}

export function StatusRing(props: {
  status: ChatStatus;
  progress?: RingProgress;
  shelved?: boolean;
  /* decorative where a word sits beside it */
  decorative?: boolean;
}): ReactElement {
  const { status, shelved = false, decorative = false } = props;
  const spins = !shelved && status === "working" && (props.progress ?? null) === null;

  return (
    <svg
      className="status-ring"
      data-status={status}
      data-shelved={shelved ? "true" : undefined}
      data-spin={spins ? "true" : undefined}
      viewBox="0 0 16 16"
      width="14"
      height="14"
      role={decorative ? undefined : "img"}
      aria-label={decorative ? undefined : STATUS_WORD[status]}
      aria-hidden={decorative ? "true" : undefined}
    >
      {shelved ? (
        <circle className="ring-shelved" cx="8" cy="8" r="6.25" />
      ) : (
        <Shape status={status} progress={props.progress ?? null} />
      )}
    </svg>
  );
}

/* ring plus plain word, no fill */
export function StatusLabel(props: { status: ChatStatus; progress?: RingProgress }): ReactElement {
  const [shown, setShown] = useState(props.status);
  const [changed, setChanged] = useState(false);

  if (shown !== props.status) {
    setShown(props.status);
    setChanged(true);
  }

  return (
    <span className="status-label" data-status={props.status}>
      <StatusRing status={props.status} progress={props.progress} decorative />
      <span key={props.status} data-fade={changed ? "true" : undefined}>
        {STATUS_WORD[props.status]}
      </span>
    </span>
  );
}

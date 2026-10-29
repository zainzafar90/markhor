import type { ReactElement } from "react";

import { StatusRing } from "../status/status-ring.tsx";
import type { RailItem, RailMark } from "./onboarding-rail.ts";
import type { Position } from "./onboarding-steps.ts";

function ZMark(): ReactElement {
  return (
    <svg className="onboarding-zmark" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
      <path
        d="M5 5h6L5 11h6"
        stroke="currentColor"
        strokeWidth="1.6"
        fill="none"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

function RailRing(props: { mark: RailMark }): ReactElement {
  switch (props.mark) {
    case "done": {
      return <StatusRing status="done" decorative />;
    }
    case "here": {
      return <StatusRing status="needs_you" decorative />;
    }
    case "skipped": {
      return <StatusRing status="queued" shelved decorative />;
    }
    case "next": {
      return <StatusRing status="queued" decorative />;
    }
  }
}

/* the steps down the side: done, here, ahead, skipped, in the status rings' own shapes */
export function OnboardingRail(props: {
  items: readonly RailItem[];
  position: Position | null;
}): ReactElement {
  return (
    <aside className="onboarding-rail" aria-label="Setup steps">
      <div className="onboarding-brand">
        <ZMark />
        <span className="onboarding-brand-name">Zenro</span>
        <span className="onboarding-brand-note">setup</span>
      </div>
      <ol className="onboarding-rail-list">
        {props.items.map((item) => (
          <li
            key={item.id}
            className="onboarding-rail-step"
            data-mark={item.mark}
            aria-current={item.mark === "here" ? "step" : undefined}
          >
            <RailRing mark={item.mark} />
            <span>{item.label}</span>
            {item.mark === "skipped" && <span className="onboarding-rail-skipped">skipped</span>}
          </li>
        ))}
      </ol>
      <div className="onboarding-rail-foot">
        {props.position && (
          <span className="onboarding-count">
            {props.position.number} of {props.position.total}
          </span>
        )}
        <span>Everything here can change later in Settings.</span>
      </div>
    </aside>
  );
}

import type { ReactElement, ReactNode } from "react";

import type { Position, StepId } from "./onboarding-steps.ts";

function Progress(props: { position: Position }): ReactElement {
  const { number, total } = props.position;

  return (
    <div className="onboarding-progress">
      <span className="onboarding-segments" aria-hidden="true">
        {Array.from({ length: total }, (_, index) => (
          <span key={index} data-on={index < number} />
        ))}
      </span>
      <span className="onboarding-count">
        {number} of {total}
      </span>
    </div>
  );
}

/* stable ref: runs once per keyed body, so focus lands on each new heading */
function focusHeading(node: HTMLHeadingElement | null): void {
  node?.focus({ preventScroll: true });
}

/* header and footer keep their place; only the body is keyed per step */
export function OnboardingFrame(props: {
  step: StepId;
  position: Position | null;
  title: string;
  line: string;
  mark?: ReactNode;
  footer: ReactNode;
  children: ReactNode;
}): ReactElement {
  const numbered = props.position !== null;

  return (
    <div className="onboarding-column" data-fixed={numbered}>
      {props.position && (
        <div className="onboarding-header">
          <Progress position={props.position} />
        </div>
      )}
      <section className="onboarding-body" key={props.step} aria-labelledby="onboarding-title">
        {props.mark}
        <h1 id="onboarding-title" ref={focusHeading} tabIndex={-1} className="onboarding-title">
          {props.title}
        </h1>
        <p className="onboarding-line">{props.line}</p>
        {props.children}
      </section>
      {numbered && <div className="onboarding-footer">{props.footer}</div>}
    </div>
  );
}

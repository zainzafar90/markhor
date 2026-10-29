import type { ReactElement, ReactNode } from "react";

import { OnboardingField } from "./field/onboarding-field.tsx";
import type { FieldVariant } from "./field/field-spec.ts";
import type { RailItem } from "./onboarding-rail.ts";
import { OnboardingRail } from "./onboarding-rail-view.tsx";
import type { Position, StepId } from "./onboarding-steps.ts";

/* the rail is hidden on a phone, so this carries the count */
function PhoneProgress(props: { position: Position }): ReactElement {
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

export type FrameProps = {
  step: StepId;
  position: Position | null;
  rail: readonly RailItem[];
  title: string;
  titleMark?: ReactNode;
  line: string;
  /* the dithered field behind the window: welcome and done only */
  field: FieldVariant | null;
  art?: ReactNode;
  footer: ReactNode;
  children: ReactNode;
};

/* rail and footer keep their place; only the body is keyed per step */
export function OnboardingFrame(props: FrameProps): ReactElement {
  const numbered = props.position !== null;

  return (
    <div className="onboarding-shell" data-numbered={numbered} data-step={props.step}>
      {props.field && <OnboardingField variant={props.field} />}
      {numbered && <OnboardingRail items={props.rail} position={props.position} />}
      <div className="onboarding-main">
        {props.position && <PhoneProgress position={props.position} />}
        <section className="onboarding-body" key={props.step} aria-labelledby="onboarding-title">
          {props.art}
          <h1 id="onboarding-title" ref={focusHeading} tabIndex={-1} className="onboarding-title">
            {props.titleMark}
            {props.title}
          </h1>
          <p className="onboarding-line">{props.line}</p>
          {props.children}
        </section>
        {numbered && <div className="onboarding-footer">{props.footer}</div>}
      </div>
    </div>
  );
}

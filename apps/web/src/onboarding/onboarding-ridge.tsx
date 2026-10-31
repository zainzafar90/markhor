import { useRef, type CSSProperties, type ReactElement } from "react";

import {
  ledgesFor,
  RIDGE_HEIGHT,
  RIDGE_LAND,
  RIDGE_LINE,
  RIDGE_WIDTH,
  ridgeY,
} from "./onboarding-ridge-model.ts";
import type { Step } from "./onboarding-steps.ts";
import { useRidgeClimb } from "./use-ridge-climb.ts";

const VIEW = `0 0 ${RIDGE_WIDTH} ${RIDGE_HEIGHT}`;

function ledgeStyle(x: number): CSSProperties {
  return {
    left: `${(x / RIDGE_WIDTH) * 100}%`,
    top: `${(ridgeY(x) / RIDGE_HEIGHT) * 100}%`,
  };
}

function Line(props: { className: string }): ReactElement {
  return (
    <svg className={props.className} viewBox={VIEW} preserveAspectRatio="none" aria-hidden="true">
      <path d={RIDGE_LINE} vectorEffect="non-scaling-stroke" />
    </svg>
  );
}

/* the progress bar: one ledge per step, the summit last */
export function OnboardingRidge(props: { steps: readonly Step[]; step: Step }): ReactElement {
  const root = useRef<HTMLDivElement>(null);
  const ledges = ledgesFor(props.steps);
  const index = Math.max(0, props.steps.indexOf(props.step));
  const target = ledges[index] ?? 0;

  useRidgeClimb(root, target);

  return (
    <div
      ref={root}
      className="setup-ridge"
      role="img"
      aria-label={`Step ${index + 1} of ${props.steps.length}`}
      data-summit={props.step === "done" || undefined}
    >
      <span className="setup-dawn" />
      <svg
        className="setup-ridge-land"
        viewBox={VIEW}
        preserveAspectRatio="none"
        aria-hidden="true"
      >
        <path d={RIDGE_LAND} />
      </svg>
      <Line className="setup-ridge-line" />
      <Line className="setup-ridge-trail" />
      {ledges.map((x, ledge) => (
        <span
          key={x}
          className="setup-ledge"
          data-passed={ledge <= index || undefined}
          style={ledgeStyle(x)}
        />
      ))}
      <span className="setup-climber" />
    </div>
  );
}

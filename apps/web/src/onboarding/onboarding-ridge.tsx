import { useRef, type CSSProperties, type ReactElement } from "react";

import { ledgesFor, RIDGE_HEIGHT, RIDGE_WIDTH, ridgeY } from "./onboarding-ridge-model.ts";
import type { Step } from "./onboarding-steps.ts";
import { useRidgeClimb } from "./use-ridge-climb.ts";

function ledgeStyle(x: number): CSSProperties {
  return {
    left: `${(x / RIDGE_WIDTH) * 100}%`,
    top: `${(ridgeY(x) / RIDGE_HEIGHT) * 100}%`,
  };
}

/* the progress bar: light follows the climb to the summit */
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
      <span className="setup-sky" />
      <span className="setup-art" />
      <span className="setup-art setup-art-lit" />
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

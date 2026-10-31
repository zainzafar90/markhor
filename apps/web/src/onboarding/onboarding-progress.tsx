import type { ReactElement } from "react";

/* dashes up to here are filled */
export function OnboardingProgress(props: { at: number; total: number }): ReactElement {
  const dashes = Array.from({ length: props.total }, (_, index) => index + 1);

  return (
    <div className="setup-progress" aria-label={`Step ${props.at} of ${props.total}`}>
      {dashes.map((dash) => (
        <span key={dash} className="setup-dash" data-on={dash <= props.at} />
      ))}
      <span className="setup-count" aria-hidden="true">
        {props.at} of {props.total}
      </span>
    </div>
  );
}

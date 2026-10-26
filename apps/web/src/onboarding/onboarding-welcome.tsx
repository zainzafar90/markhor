import type { ReactElement } from "react";

export function WelcomeMark(): ReactElement {
  return (
    <svg className="onboarding-logo" viewBox="0 0 16 16" aria-hidden="true">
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

export function OnboardingWelcome(props: { label: string; onStart(): void }): ReactElement {
  return (
    <div className="onboarding-finish">
      <button type="button" className="button primary onboarding-wide" onClick={props.onStart}>
        {props.label}
      </button>
    </div>
  );
}

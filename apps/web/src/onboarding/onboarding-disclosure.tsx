import type { ReactElement, ReactNode } from "react";

/* plain sentence outside; raw text opens on demand */
export function OnboardingDisclosure(props: { label: string; children: ReactNode }): ReactElement {
  return (
    <details className="onboarding-disclosure">
      <summary>{props.label}</summary>
      {props.children}
    </details>
  );
}

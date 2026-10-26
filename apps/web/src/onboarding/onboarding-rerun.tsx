import { useId, type ReactElement } from "react";

import { onboardingStore } from "./use-onboarding-record.ts";

/* starts the lazy flow from Welcome; nothing else changes */
export function OnboardingRerun(): ReactElement {
  const titleId = useId();

  return (
    <section aria-labelledby={titleId}>
      <h3 id={titleId} className="sidebar-section-title">
        Setup
      </h3>
      <button type="button" className="button" onClick={onboardingStore.restart}>
        Run setup again…
      </button>
    </section>
  );
}

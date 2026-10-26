import type { ReactElement } from "react";

import type { FooterModel, PrimaryAction } from "./onboarding-footer.ts";

export type FooterHandlers = {
  onBack(): void;
  onSkip(): void;
  onPrimary(action: PrimaryAction): void;
};

/* the reason line holds its height, so buttons never move */
export function OnboardingFooterBar(props: {
  model: FooterModel;
  handlers: FooterHandlers;
}): ReactElement {
  const { model, handlers } = props;
  const { primary } = model;

  return (
    <>
      <div className="onboarding-actions">
        {model.back ? (
          <button type="button" className="button quiet" onClick={handlers.onBack}>
            Back
          </button>
        ) : (
          <span />
        )}
        <div className="onboarding-actions-end">
          {model.skip && (
            <button type="button" className="button quiet" onClick={handlers.onSkip}>
              Skip
            </button>
          )}
          {primary && (
            <button
              type="button"
              className="button primary"
              aria-describedby={primary.reason === null ? undefined : "onboarding-reason"}
              onClick={() => handlers.onPrimary(primary.action)}
            >
              {primary.label}
            </button>
          )}
        </div>
      </div>
      <p id="onboarding-reason" className="onboarding-reason">
        {primary?.reason ?? ""}
      </p>
    </>
  );
}

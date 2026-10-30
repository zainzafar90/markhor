import type { ReactElement } from "react";

import type { FooterModel, PrimaryAction } from "./onboarding-footer.ts";

export type SummaryLine = { label: string; value: string };

export function OnboardingDone(props: {
  lines: readonly SummaryLine[];
  model: FooterModel;
  onPrimary(action: PrimaryAction): void;
  onLater(): void;
}): ReactElement {
  const { primary } = props.model;

  return (
    <>
      <dl className="onboarding-summary">
        {props.lines.map((line) => (
          <div key={line.label}>
            <dt>{line.label}</dt>
            <dd>{line.value}</dd>
          </div>
        ))}
      </dl>
      <div className="onboarding-finish">
        {props.model.later && (
          <button type="button" className="button onboarding-pill" onClick={props.onLater}>
            I'll do this later
          </button>
        )}
        {primary && (
          <button
            type="button"
            className="button primary onboarding-pill"
            onClick={() => props.onPrimary(primary.action)}
          >
            {primary.label}
          </button>
        )}
      </div>
    </>
  );
}

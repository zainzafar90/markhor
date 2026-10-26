import type { ReactElement } from "react";

import { CheckIcon } from "../markdown/code-icons.tsx";
import type { FooterModel, PrimaryAction } from "./onboarding-footer.ts";

export type SummaryLine = { label: string; value: string };

export function DoneMark(): ReactElement {
  return (
    <span className="onboarding-check" aria-hidden="true">
      <CheckIcon />
    </span>
  );
}

/* what is ready, one row per area */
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
        {primary && (
          <button
            type="button"
            className="button primary onboarding-wide"
            onClick={() => props.onPrimary(primary.action)}
          >
            {primary.label}
          </button>
        )}
        {props.model.later && (
          <button type="button" className="button quiet" onClick={props.onLater}>
            I'll do this later
          </button>
        )}
      </div>
    </>
  );
}

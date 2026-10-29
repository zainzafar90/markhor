import type { ReactElement } from "react";

import type { FooterModel, PrimaryAction } from "./onboarding-footer.ts";
import { OnboardingKeysCard } from "./onboarding-keys-card.tsx";

export type SummaryLine = { label: string; value: string };

/* what is ready, one row per area, then the keys worth knowing once */
export function OnboardingDone(props: {
  lines: readonly SummaryLine[];
  model: FooterModel;
  showKeys: boolean;
  onSeen(): void;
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
      {props.showKeys && <OnboardingKeysCard onSeen={props.onSeen} />}
      <div className="onboarding-finish">
        {primary && (
          <button
            type="button"
            className="button primary onboarding-wide"
            onClick={() => props.onPrimary(primary.action)}
          >
            {primary.label}
            <span className="kbd">↵</span>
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

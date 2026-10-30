import type { ReactElement } from "react";

import { onboardingStore } from "../../onboarding/use-onboarding-record.ts";
import { SettingsGroup, SettingsRow } from "../page/settings-row.tsx";

export function AboutSection(): ReactElement {
  return (
    <>
      <SettingsGroup title="This build">
        <SettingsRow title="Markhor" note="Runs in your browser; your servers do the work.">
          <span className="settings-unit">Version {MARKHOR_VERSION}</span>
        </SettingsRow>
      </SettingsGroup>
      <SettingsGroup title="Setup">
        <SettingsRow
          title="Run setup again"
          note="Walks through agents, projects and notifications. Nothing is reset."
        >
          <button type="button" className="button small" onClick={onboardingStore.restart}>
            Run setup
          </button>
        </SettingsRow>
      </SettingsGroup>
    </>
  );
}

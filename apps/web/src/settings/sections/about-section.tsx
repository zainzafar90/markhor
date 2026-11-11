import type { ReactElement } from "react";

import { onboardingStore } from "../../onboarding/use-onboarding-record.ts";
import { UpdateSettingsGroup } from "../../update/update-settings-group.tsx";
import { ChannelPill } from "../channel/channel-pill.tsx";
import { SettingsGroup, SettingsRow } from "../page/settings-row.tsx";

export function AboutSection(): ReactElement {
  return (
    <>
      <SettingsGroup title="This build">
        <SettingsRow title="Markhor" note="Runs in your browser; your servers do the work.">
          <ChannelPill />
          <span className="settings-unit settings-mono">Version {MARKHOR_VERSION}</span>
        </SettingsRow>
      </SettingsGroup>
      <UpdateSettingsGroup />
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

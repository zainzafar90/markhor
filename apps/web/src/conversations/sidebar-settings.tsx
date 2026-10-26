import { lazy, Suspense, type ReactElement } from "react";

import type { Harness } from "../contract/harness-contract.ts";
import { DictationSettingsPanel } from "../dictation/dictation-settings-panel.tsx";
import { EnvironmentSettings } from "../environments/environment-settings.tsx";
import { EditorSettings } from "../file-links/editor-settings.tsx";
import { HARNESS_LABEL, type HarnessPicker as Picker } from "../harness/harness-choice.ts";
import { HarnessPicker } from "../harness/harness-picker.tsx";
import { MathToggle } from "../markdown/rich-math-toggle.tsx";
import { OnboardingRerun } from "../onboarding/onboarding-rerun.tsx";
import { NotifyToggle } from "../notifications/notify-toggle.tsx";
import { PushToggle } from "../push/push-toggle.tsx";
import { ShortcutSettingsEntry } from "../shortcuts/shortcut-settings-entry.tsx";
import { ThemePicker } from "../theme/theme-picker.tsx";
import { TimelineToggle } from "../timeline/timeline-toggle.tsx";

const VoiceModeSettingsPanel = lazy(() =>
  import("../voice/voice-mode-settings-panel.tsx").then((module) => ({
    default: module.VoiceModeSettingsPanel,
  })),
);

function AgentLine(props: { picker: Picker }): ReactElement | null {
  const { picker } = props;

  if (picker.kind === "single") {
    return <p className="sidebar-note">New chats use {HARNESS_LABEL[picker.harness]}.</p>;
  }

  if (picker.kind === "unknown") {
    return <p className="sidebar-note">Checking which agents are on…</p>;
  }

  return null;
}

export function SidebarSettings(props: {
  picker: Picker;
  onChoose(harness: Harness): void;
  onOpenWorktrees(envKey: string): void;
}): ReactElement {
  return (
    <section className="sidebar-settings">
      <h2 className="sidebar-section-title">Settings</h2>
      <ThemePicker />
      <HarnessPicker picker={props.picker} onChoose={props.onChoose} />
      <AgentLine picker={props.picker} />
      <p className="sidebar-note">Project chats use the project's agent.</p>
      <NotifyToggle />
      <PushToggle />
      <TimelineToggle />
      <MathToggle />
      <EditorSettings />
      <ShortcutSettingsEntry />
      <DictationSettingsPanel />
      <Suspense fallback={null}>
        <VoiceModeSettingsPanel />
      </Suspense>
      <EnvironmentSettings onOpenWorktrees={props.onOpenWorktrees} />
      <OnboardingRerun />
    </section>
  );
}

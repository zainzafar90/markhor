import { lazy, Suspense, type ReactElement } from "react";

import { ConnectionsEntry } from "../connections/connections-entry.tsx";
import type { AcpAgent } from "../contract/acp-agent-contract.ts";
import { DictationSettingsPanel } from "../dictation/dictation-settings-panel.tsx";
import { EditorSettings } from "../file-links/editor-settings.tsx";
import { acpKey, optionLabel, type HarnessPicker as Picker } from "../harness/harness-choice.ts";
import { HarnessPicker } from "../harness/harness-picker.tsx";
import { MathToggle } from "../markdown/rich-math-toggle.tsx";
import { OnboardingRerun } from "../onboarding/onboarding-rerun.tsx";
import { NotifyToggle } from "../notifications/notify-toggle.tsx";
import { PushToggle } from "../push/push-toggle.tsx";
import { ShortcutSettingsEntry } from "../shortcuts/shortcut-settings-entry.tsx";
import { RoundnessPicker } from "../theme/roundness-picker.tsx";
import { ThemePicker } from "../theme/theme-picker.tsx";
import { TimelineToggle } from "../timeline/timeline-toggle.tsx";
import { WorktreeSettingsEntry } from "../worktrees/settings/worktree-settings-entry.tsx";

const VoiceModeSettingsPanel = lazy(() =>
  import("../voice/voice-mode-settings-panel.tsx").then((module) => ({
    default: module.VoiceModeSettingsPanel,
  })),
);

function AgentLine(props: { picker: Picker; acpAgents: readonly AcpAgent[] }): ReactElement | null {
  const { picker } = props;

  if (picker.kind === "single") {
    const key = picker.acpAgent === undefined ? picker.harness : acpKey(picker.acpAgent);

    return <p className="sidebar-note">New chats use {optionLabel(key, props.acpAgents)}.</p>;
  }

  if (picker.kind === "unknown") {
    return <p className="sidebar-note">Checking which agents are on…</p>;
  }

  return null;
}

export function SidebarSettings(props: {
  picker: Picker;
  acpAgents: readonly AcpAgent[];
  onChoose(key: string): void;
}): ReactElement {
  return (
    <section className="sidebar-settings">
      <h2 className="sidebar-section-title">Settings</h2>
      <ThemePicker />
      <RoundnessPicker />
      <HarnessPicker picker={props.picker} acpAgents={props.acpAgents} onChoose={props.onChoose} />
      <AgentLine picker={props.picker} acpAgents={props.acpAgents} />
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
      <WorktreeSettingsEntry />
      <ConnectionsEntry />
      <OnboardingRerun />
    </section>
  );
}

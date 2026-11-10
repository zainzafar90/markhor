import type { ReactElement } from "react";

import { acpKey, optionLabel } from "../../harness/harness-choice.ts";
import { useHarnessPicker } from "../../harness/use-harness-picker.ts";
import { singleDollarFlag, useFlag } from "../../markdown/rich/rich-flag-store.ts";
import { deviceStorage } from "../device-storage.ts";
import { SettingsGroup, SettingsRow } from "../page/settings-row.tsx";
import { SettingsSelect } from "../page/settings-select.tsx";
import { SettingsSwitch } from "../page/settings-switch.tsx";
import { saveTimelineShown, useTimelineShown } from "../../timeline/timeline-setting.ts";
import { saveWorkMode, useWorkMode } from "../../transcript/fold/turn-fold-setting.ts";
import {
  EffortDisplayRow,
  SendKeyRow,
  TimestampRow,
  ToolDisplayRow,
} from "./feel/feel-chat-rows.tsx";
import { DiffFlagRows } from "./diff/diff-flag-rows.tsx";
import { FollowUpRow } from "./chat/follow-up-row.tsx";
import { SlashSkillsRow } from "./diff/slash-skills-row.tsx";
import { EditorRows } from "./editor-rows.tsx";
import { SidebarViewRows } from "./sidebar/sidebar-view-rows.tsx";
import { SnoozePresetsRow } from "./snooze/snooze-presets-row.tsx";

function AgentRow(): ReactElement {
  const { picker, acpAgents, choose } = useHarnessPicker();
  const note = "Project chats use the project's agent.";

  if (picker.kind === "choose") {
    return (
      <SettingsRow title="Agent for new chats" note={note}>
        <SettingsSelect
          label="Agent for new chats"
          value={picker.selected}
          choices={picker.options.map((key) => ({
            value: key,
            label: optionLabel(key, acpAgents),
          }))}
          onChange={choose}
        />
      </SettingsRow>
    );
  }

  if (picker.kind === "unknown") {
    return <SettingsRow title="Agent for new chats" note="Checking which agents are on…" />;
  }

  const key = picker.acpAgent === undefined ? picker.harness : acpKey(picker.acpAgent);

  return (
    <SettingsRow title="Agent for new chats" note={note}>
      <span className="settings-unit">{optionLabel(key, acpAgents)}</span>
    </SettingsRow>
  );
}

function TimelineRow(): ReactElement {
  const shown = useTimelineShown();

  return (
    <SettingsRow
      title="Chat timeline strip"
      note="Marks each prompt beside wide chats; click one to jump there."
    >
      <SettingsSwitch
        label="Chat timeline strip"
        checked={shown}
        onChange={(next) => {
          if (!saveTimelineShown(deviceStorage(), next)) {
            console.warn("markhor: timeline setting not saved");
          }
        }}
      />
    </SettingsRow>
  );
}

function WorkRow(): ReactElement {
  const mode = useWorkMode();

  return (
    <SettingsRow
      title="Show work after a turn"
      note="Folded keeps the answer and hides the steps behind Worked for."
    >
      <SettingsSelect
        label="Show work after a turn"
        value={mode}
        choices={[
          { value: "folded", label: "Folded" },
          { value: "open", label: "Open" },
        ]}
        onChange={(next) => {
          if (!saveWorkMode(deviceStorage(), next)) {
            console.warn("markhor: work setting not saved");
          }
        }}
      />
    </SettingsRow>
  );
}

function MathRow(): ReactElement {
  const on = useFlag(singleDollarFlag);

  return (
    <SettingsRow
      title="Math between single dollar signs"
      note={'Off by default, so "$5 to $10" stays text. Double dollars always work.'}
    >
      <SettingsSwitch
        label="Math between single dollar signs"
        checked={on}
        onChange={(next) => {
          if (!singleDollarFlag.set(next)) {
            console.warn("markhor: math setting not saved");
          }
        }}
      />
    </SettingsRow>
  );
}

export function GeneralSection(): ReactElement {
  return (
    <>
      <SettingsGroup title="New chats">
        <AgentRow />
      </SettingsGroup>
      <EditorRows />
      <SettingsGroup title="Chat view">
        <TimelineRow />
        <WorkRow />
        <ToolDisplayRow />
        <EffortDisplayRow />
        <TimestampRow />
        <SendKeyRow />
        <MathRow />
        <SnoozePresetsRow />
        <SlashSkillsRow />
        <FollowUpRow />
      </SettingsGroup>
      <SettingsGroup title="Diffs and code">
        <DiffFlagRows />
      </SettingsGroup>
      <SettingsGroup title="Sidebar">
        <SidebarViewRows />
      </SettingsGroup>
    </>
  );
}

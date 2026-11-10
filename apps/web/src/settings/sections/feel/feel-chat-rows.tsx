import type { ReactElement } from "react";

import {
  EFFORT_DISPLAYS,
  effortDisplaySetting,
  type EffortDisplay,
} from "../../../feel/effort/feel-effort-display.ts";
import { SEND_KEYS, sendKeySetting, type SendKey } from "../../../feel/feel-send-key.ts";
import {
  TIMESTAMP_FORMATS,
  timestampSetting,
  type TimestampFormat,
} from "../../../feel/feel-timestamp.ts";
import {
  TOOL_DISPLAYS,
  toolDisplaySetting,
  type ToolDisplay,
} from "../../../feel/feel-tool-display.ts";
import { SettingsRow } from "../../page/settings-row.tsx";
import { SettingsSelect } from "../../page/settings-select.tsx";

const TIME_LABELS: Record<TimestampFormat, string> = {
  relative: "Relative",
  "12h": "12-hour",
  "24h": "24-hour",
};

const SEND_LABELS: Record<SendKey, string> = {
  enter: "Enter",
  "mod-enter": "Cmd or Ctrl+Enter",
};

const TOOL_LABELS: Record<ToolDisplay, string> = {
  all: "Show all",
  "hide-successful": "Hide successful",
  "hide-all": "Hide all",
  zen: "Zen",
};

const EFFORT_LABELS: Record<EffortDisplay, string> = {
  gauge: "Gauge",
  label: "Label",
  bars: "Bars",
};

function choicesOf<T extends string>(
  values: readonly T[],
  labels: Record<T, string>,
): { value: T; label: string }[] {
  return values.map((value) => ({ value, label: labels[value] }));
}

export function TimestampRow(): ReactElement {
  return (
    <SettingsRow title="Message times" note="Relative reads like 4 min, then the clock.">
      <SettingsSelect
        label="Message times"
        value={timestampSetting.use()}
        choices={choicesOf(TIMESTAMP_FORMATS, TIME_LABELS)}
        onChange={(next) => {
          if (!timestampSetting.set(next)) {
            console.warn("markhor: time format not saved");
          }
        }}
      />
    </SettingsRow>
  );
}

export function SendKeyRow(): ReactElement {
  return (
    <SettingsRow title="Send with" note="The other key adds a new line. Shift+Enter always does.">
      <SettingsSelect
        label="Send with"
        value={sendKeySetting.use()}
        choices={choicesOf(SEND_KEYS, SEND_LABELS)}
        onChange={(next) => {
          if (!sendKeySetting.set(next)) {
            console.warn("markhor: send key not saved");
          }
        }}
      />
    </SettingsRow>
  );
}

export function ToolDisplayRow(): ReactElement {
  return (
    <SettingsRow
      title="Tool calls"
      note="Failed calls and plans always show. Zen also keeps only the last reply of each run."
    >
      <SettingsSelect
        label="Tool calls"
        value={toolDisplaySetting.use()}
        choices={choicesOf(TOOL_DISPLAYS, TOOL_LABELS)}
        onChange={(next) => {
          if (!toolDisplaySetting.set(next)) {
            console.warn("markhor: tool call setting not saved");
          }
        }}
      />
    </SettingsRow>
  );
}

export function EffortDisplayRow(): ReactElement {
  return (
    <SettingsRow title="Effort display" note="How the model button shows the effort level.">
      <SettingsSelect
        label="Effort display"
        value={effortDisplaySetting.use()}
        choices={choicesOf(EFFORT_DISPLAYS, EFFORT_LABELS)}
        onChange={(next) => {
          if (!effortDisplaySetting.set(next)) {
            console.warn("markhor: effort display not saved");
          }
        }}
      />
    </SettingsRow>
  );
}

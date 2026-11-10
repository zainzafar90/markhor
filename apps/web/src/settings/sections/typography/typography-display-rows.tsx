import { useState, useSyncExternalStore, type ReactElement } from "react";

import { Segmented, type SegmentOption } from "../../../ui/segmented.tsx";
import {
  saveChatWidth,
  saveSmoothing,
  typographyStore,
} from "../../../typography/typography-store.ts";
import {
  parseChatWidth,
  parseSmoothing,
  type ChatWidth,
  type Smoothing,
} from "../../../typography/typography-values.ts";
import { SettingsProblem, SettingsRow } from "../../page/settings-row.tsx";

const SMOOTHING: readonly SegmentOption<Smoothing>[] = [
  { value: "antialiased", label: "Antialiased" },
  { value: "auto", label: "Auto" },
];

const WIDTHS: readonly SegmentOption<ChatWidth>[] = [
  { value: "comfortable", label: "Comfortable" },
  { value: "wide", label: "Wide" },
  { value: "full", label: "Full" },
];

export function TypographyDisplayRows(): ReactElement {
  const { smoothing, width } = useSyncExternalStore(typographyStore.subscribe, typographyStore.get);
  const [failed, setFailed] = useState(false);

  return (
    <>
      <SettingsRow title="Font smoothing" note="Auto lets macOS pick; antialiased looks lighter.">
        <Segmented
          label="Font smoothing"
          options={SMOOTHING}
          value={smoothing}
          onChange={(next) => setFailed(!saveSmoothing(parseSmoothing(next)))}
        />
      </SettingsRow>
      <SettingsRow title="Chat width" note="How wide messages and the prompt may grow.">
        <Segmented
          label="Chat width"
          options={WIDTHS}
          value={width}
          onChange={(next) => setFailed(!saveChatWidth(parseChatWidth(next)))}
        />
      </SettingsRow>
      {failed && <SettingsProblem>This browser would not save the setting.</SettingsProblem>}
    </>
  );
}

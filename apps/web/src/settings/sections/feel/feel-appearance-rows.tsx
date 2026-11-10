import { useSyncExternalStore, type ReactElement } from "react";

import { Segmented, type SegmentOption } from "../../../ui/segmented.tsx";
import { MAX_CONTRAST_LEVEL, MIN_CONTRAST_LEVEL } from "../../../feel/feel-contrast-adjust.ts";
import {
  CONTRAST_STEP,
  contrastLevel,
  contrastSetting,
  saveContrastLevel,
} from "../../../feel/feel-contrast-setting.ts";
import {
  PANEL_MOTIONS,
  panelMotionSetting,
  type PanelMotion,
} from "../../../feel/feel-panel-motion.ts";
import { themeStore } from "../../../theme/theme-store.ts";
import { SettingsRow } from "../../page/settings-row.tsx";
import "./feel-appearance-rows.css";

const MOTION_LABELS: Record<PanelMotion, string> = {
  normal: "Normal",
  fast: "Fast",
  off: "Off",
};

const MOTION_OPTIONS: readonly SegmentOption<PanelMotion>[] = PANEL_MOTIONS.map((value) => ({
  value,
  label: MOTION_LABELS[value],
}));

export function ContrastRow(): ReactElement {
  const level = useSyncExternalStore(contrastSetting.subscribe, contrastLevel);

  return (
    <SettingsRow
      title="Contrast"
      note="Text and borders. Never drops under the theme's readable minimum."
      htmlFor="feel-contrast"
    >
      <input
        id="feel-contrast"
        className="feel-slider"
        type="range"
        min={MIN_CONTRAST_LEVEL}
        max={MAX_CONTRAST_LEVEL}
        step={CONTRAST_STEP}
        value={level}
        aria-valuetext={`${level} percent`}
        onChange={(event) => {
          if (!saveContrastLevel(Number(event.currentTarget.value))) {
            console.warn("markhor: contrast setting not saved");
          }

          themeStore.endPreview();
        }}
      />
      <span className="settings-unit">{level}%</span>
    </SettingsRow>
  );
}

export function PanelMotionRow(): ReactElement {
  const value = panelMotionSetting.use();

  return (
    <SettingsRow
      title="Panel animation"
      note="Speed of panels and menus. Your device's reduced motion setting always wins."
    >
      <Segmented
        label="Panel animation"
        options={MOTION_OPTIONS}
        value={value}
        onChange={(next) => {
          if (!panelMotionSetting.set(next)) {
            console.warn("markhor: panel animation setting not saved");
          }
        }}
      />
    </SettingsRow>
  );
}

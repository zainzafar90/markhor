import { useSyncExternalStore, type CSSProperties, type ReactElement } from "react";

import { MAX_CONTRAST_LEVEL, MIN_CONTRAST_LEVEL } from "../../../feel/feel-contrast-adjust.ts";
import {
  CONTRAST_STEP,
  contrastLevel,
  contrastSetting,
  saveContrastLevel,
} from "../../../feel/feel-contrast-setting.ts";
import {
  MAX_PANEL_MS,
  MIN_PANEL_MS,
  PANEL_MS_STEP,
  panelMotionMs,
  panelMotionSetting,
  savePanelMotionMs,
} from "../../../feel/feel-panel-motion.ts";
import { themeStore } from "../../../theme/theme-store.ts";
import { SettingsRow } from "../../page/settings-row.tsx";
import "./feel-appearance-rows.css";

function fillOf(value: number, min: number, max: number): CSSProperties {
  return { "--fill": `${((value - min) / (max - min)) * 100}%` } as CSSProperties;
}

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
        style={fillOf(level, MIN_CONTRAST_LEVEL, MAX_CONTRAST_LEVEL)}
        aria-valuetext={`${level} percent`}
        onChange={(event) => {
          if (!saveContrastLevel(Number(event.currentTarget.value))) {
            console.warn("markhor: contrast setting not saved");
          }

          themeStore.endPreview();
        }}
      />
      <span className="settings-value">{level}%</span>
    </SettingsRow>
  );
}

export function PanelMotionRow(): ReactElement {
  const ms = useSyncExternalStore(panelMotionSetting.subscribe, panelMotionMs);

  return (
    <SettingsRow
      title="Panel animation"
      note="Duration of panels and menus. Your device's reduced motion setting always wins."
      htmlFor="feel-panel-motion"
    >
      <input
        id="feel-panel-motion"
        className="feel-slider"
        type="range"
        min={MIN_PANEL_MS}
        max={MAX_PANEL_MS}
        step={PANEL_MS_STEP}
        value={ms}
        style={fillOf(ms, MIN_PANEL_MS, MAX_PANEL_MS)}
        aria-valuetext={ms === 0 ? "No animation" : `${ms} milliseconds`}
        onChange={(event) => {
          if (!savePanelMotionMs(Number(event.currentTarget.value))) {
            console.warn("markhor: panel animation setting not saved");
          }
        }}
      />
      <span className="settings-value">{ms === 0 ? "Off" : `${ms} ms`}</span>
    </SettingsRow>
  );
}

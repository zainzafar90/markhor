import { createEnumSetting } from "./feel-enum-setting.ts";

export const PANEL_MOTIONS = ["normal", "fast", "off"] as const;

export type PanelMotion = (typeof PANEL_MOTIONS)[number];

export const panelMotionSetting = createEnumSetting(
  "markhor.panel-motion",
  PANEL_MOTIONS,
  "normal",
);

/* before first paint; the css scales the motion tokens */
export function applyPanelMotion(root: Pick<Element, "setAttribute">): void {
  root.setAttribute("data-panel-motion", panelMotionSetting.get());
  panelMotionSetting.subscribe(() =>
    root.setAttribute("data-panel-motion", panelMotionSetting.get()),
  );
}

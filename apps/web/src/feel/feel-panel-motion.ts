import { createEnumSetting } from "./feel-enum-setting.ts";

export const PANEL_MOTIONS = ["normal", "fast", "off"] as const;

export type PanelMotion = (typeof PANEL_MOTIONS)[number];

export const panelMotionSetting = createEnumSetting(
  "markhor.panel-motion",
  PANEL_MOTIONS,
  "normal",
);

export function applyPanelMotion(root: Pick<Element, "setAttribute">): void {
  root.setAttribute("data-panel-motion", panelMotionSetting.get());
  panelMotionSetting.subscribe(() =>
    root.setAttribute("data-panel-motion", panelMotionSetting.get()),
  );
}

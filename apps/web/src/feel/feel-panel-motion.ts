import { createEnumSetting } from "./feel-enum-setting.ts";

export const MIN_PANEL_MS = 0;
export const MAX_PANEL_MS = 400;
export const PANEL_MS_STEP = 20;
export const DEFAULT_PANEL_MS = 200;

const STEPS = Array.from({ length: (MAX_PANEL_MS - MIN_PANEL_MS) / PANEL_MS_STEP + 1 }, (_, i) =>
  String(MIN_PANEL_MS + i * PANEL_MS_STEP),
);

export const panelMotionSetting = createEnumSetting(
  "markhor.panel-motion-ms",
  STEPS,
  String(DEFAULT_PANEL_MS),
);

export function panelMotionMs(): number {
  return Number(panelMotionSetting.get());
}

export function savePanelMotionMs(ms: number): boolean {
  return panelMotionSetting.set(String(ms));
}

/* tokens scale from a 200 ms base */
export function panelMotionScale(ms: number): string {
  return String(ms / DEFAULT_PANEL_MS);
}

export function applyPanelMotion(root: Pick<HTMLElement, "style">): void {
  const apply = (): void =>
    root.style.setProperty("--motion-user-scale", panelMotionScale(panelMotionMs()));

  apply();
  panelMotionSetting.subscribe(apply);
}

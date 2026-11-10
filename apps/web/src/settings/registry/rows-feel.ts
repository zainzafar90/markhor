import { settingRow } from "./settings-row-spec.ts";

export const FEEL_GENERAL_ROWS = [
  settingRow("general", "Tool calls", "hide show successful tools display", async () => {
    const { toolDisplaySetting } = await import("../../feel/feel-tool-display.ts");

    return toolDisplaySetting.set("all");
  }),
  settingRow("general", "Message times", "timestamp relative 12 24 hour clock", async () => {
    const { timestampSetting } = await import("../../feel/feel-timestamp.ts");

    return timestampSetting.set("relative");
  }),
  settingRow("general", "Send with", "enter key cmd ctrl submit newline", async () => {
    const { sendKeySetting } = await import("../../feel/feel-send-key.ts");

    return sendKeySetting.set("enter");
  }),
  settingRow("general", "Snooze durations", "snooze presets minutes hours days", async () => {
    const { saveSnoozePresets } = await import("../../conversations/snooze/snooze-presets.ts");

    return saveSnoozePresets(null);
  }),
];

export const FEEL_APPEARANCE_ROWS = [
  settingRow("appearance", "Contrast", "text borders slider readable", async () => {
    const { saveContrastLevel } = await import("../../feel/feel-contrast-setting.ts");
    const { DEFAULT_CONTRAST_LEVEL } = await import("../../feel/feel-contrast-adjust.ts");

    const { themeStore } = await import("../../theme/theme-store.ts");
    const saved = saveContrastLevel(DEFAULT_CONTRAST_LEVEL);

    themeStore.endPreview();

    return saved;
  }),
  settingRow("appearance", "Panel animation", "motion speed fast off reduced", async () => {
    const { panelMotionSetting } = await import("../../feel/feel-panel-motion.ts");

    return panelMotionSetting.set("normal");
  }),
];

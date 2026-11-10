import { settingRow } from "./settings-row-spec.ts";

export const CHAT17_ROWS = [
  settingRow("general", "Effort display", "effort label bars gauge model button", async () => {
    const { effortDisplaySetting } = await import("../../feel/effort/feel-effort-display.ts");

    return effortDisplaySetting.set("gauge");
  }),
];

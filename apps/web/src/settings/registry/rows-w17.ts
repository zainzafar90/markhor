import { settingRow } from "./settings-row-spec.ts";

export const W17_ROWS = [
  settingRow("general", "Effort display", "effort label bars gauge model button", async () => {
    const { effortDisplaySetting } = await import("../../feel/effort/feel-effort-display.ts");

    return effortDisplaySetting.set("label");
  }),
  settingRow("general", "Working shelf", "sidebar running chats shelf top", async () => {
    const { workingShelfSetting } = await import("../../sidebar/shelf/working-shelf.ts");

    return workingShelfSetting.set("off");
  }),
];

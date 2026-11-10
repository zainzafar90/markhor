import { settingRow } from "./settings-row-spec.ts";

export const W17_SIDE_ROWS = [
  settingRow("general", "Working shelf", "sidebar running chats shelf top", async () => {
    const { workingShelfSetting } = await import("../../sidebar/shelf/working-shelf.ts");

    return workingShelfSetting.set("off");
  }),
];

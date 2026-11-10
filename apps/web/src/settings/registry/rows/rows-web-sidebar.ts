import { settingRow } from "../settings-row-spec.ts";

export const WEB_SIDEBAR_ROWS = [
  settingRow("general", "Settle idle chats after", "settled days quiet idle sidebar", async () => {
    const { settleDaysSetting } =
      await import("../../../sidebar/settle/sidebar-settle-settings.ts");

    return settleDaysSetting.set("3");
  }),
];

import { settingRow } from "../settings-row-spec.ts";

export const WEB_SIDEBAR_ROWS = [
  settingRow(
    "general",
    "Shelve chats after",
    "shelf shelved settle days quiet idle never sidebar",
    async () => {
      const { shelveAfterSetting } = await import("../../../sidebar/shelve/shelve-settings.ts");

      return shelveAfterSetting.set("3");
    },
  ),
  settingRow(
    "general",
    "Keep chats with open PRs on the Deck",
    "shelve shelf pull request draft deck keep",
    async () => {
      const { keepOpenPrsSetting } = await import("../../../sidebar/shelve/shelve-settings.ts");

      return keepOpenPrsSetting.set("on");
    },
  ),
  settingRow("general", "Confirm before unpinning", "ask unpin chats bulk skip", async () => {
    const { unpinConfirmSetting } = await import("../../../sidebar/sidebar-confirm-settings.ts");

    return unpinConfirmSetting.set("skip");
  }),
];

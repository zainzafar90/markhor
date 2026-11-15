import { settingRow } from "../settings-row-spec.ts";

export const WEB_SIDEBAR_ROWS = [
  settingRow(
    "general",
    "Shelve chats after",
    "shelf shelved settle days quiet idle never sidebar",
    async () => {
      const { changeShelf } = await import("../../../sidebar/shelve/shelf-write.ts");

      return (await changeShelf({ after: "3" })) === null;
    },
  ),
  settingRow(
    "general",
    "Keep chats with open PRs on the Deck",
    "shelve shelf pull request draft deck keep",
    async () => {
      const { changeShelf } = await import("../../../sidebar/shelve/shelf-write.ts");

      return (await changeShelf({ keepOpenPrs: true })) === null;
    },
  ),
  settingRow("general", "Confirm before unpinning", "ask unpin chats bulk skip", async () => {
    const { unpinConfirmSetting } = await import("../../../sidebar/sidebar-confirm-settings.ts");

    return unpinConfirmSetting.set("skip");
  }),
];

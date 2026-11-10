import { settingRow } from "./settings-row-spec.ts";

export const SIDEBAR_ROWS = [
  settingRow("general", "Sidebar sort", "chats order last activity created name", async () => {
    const { chatSortSetting } = await import("../../sidebar/sidebar-view-settings.ts");

    return chatSortSetting.set("activity");
  }),
  settingRow("general", "Sidebar grouping", "chats project status flat list", async () => {
    const { chatGroupingSetting } = await import("../../sidebar/sidebar-view-settings.ts");

    return chatGroupingSetting.set("project");
  }),
  settingRow("general", "Project order", "drag reorder projects sidebar", async () => {
    const { saveProjectOrder } = await import("../../sidebar/sidebar-project-order.ts");

    return saveProjectOrder([]);
  }),
];

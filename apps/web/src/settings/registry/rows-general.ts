import { settingRow } from "./settings-row-spec.ts";

export const GENERAL_ROWS = [
  settingRow("general", "Agent for new chats", "default agent harness claude codex"),
  settingRow("general", "Open files in", "editor vs code cursor zed ssh cmd click", async () => {
    const { saveEditor } = await import("../../file-links/editor-preferences.ts");
    const { deviceStorage } = await import("../device-storage.ts");

    return saveEditor(deviceStorage(), "vscode");
  }),
  settingRow("general", "Chat timeline strip", "prompts jump minimap", async () => {
    const { saveTimelineShown } = await import("../../timeline/timeline-setting.ts");
    const { deviceStorage } = await import("../device-storage.ts");

    return saveTimelineShown(deviceStorage(), true);
  }),
  settingRow(
    "general",
    "Show work after a turn",
    "folded open steps tools worked for",
    async () => {
      const { saveWorkMode } = await import("../../transcript/fold/turn-fold-setting.ts");
      const { deviceStorage } = await import("../device-storage.ts");

      return saveWorkMode(deviceStorage(), "folded");
    },
  ),
  settingRow("general", "Math between single dollar signs", "latex katex equations", async () => {
    const { singleDollarFlag } = await import("../../markdown/rich/rich-flag-store.ts");

    return singleDollarFlag.set(false);
  }),
];

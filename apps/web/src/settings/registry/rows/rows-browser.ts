import { settingRow } from "../settings-row-spec.ts";

export const BROWSER_ROWS = [
  settingRow(
    "browser",
    "Default preview width",
    "browser preview viewport tablet phone",
    async () => {
      const { savePreviewWidth } = await import("../../../preview/width/preview-width-store.ts");
      const { deviceStorage } = await import("../../device-storage.ts");

      return savePreviewWidth(deviceStorage(), "full");
    },
  ),
];

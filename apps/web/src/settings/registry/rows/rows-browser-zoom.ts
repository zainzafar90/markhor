import { settingRow } from "../settings-row-spec.ts";

export const BROWSER_ZOOM_ROWS = [
  settingRow(
    "browser",
    "Default preview zoom",
    "browser preview zoom scale size percent magnify",
    async () => {
      const { savePreviewZoom } = await import("../../../preview/zoom/preview-zoom-store.ts");
      const { deviceStorage } = await import("../../device-storage.ts");

      return savePreviewZoom(deviceStorage(), 100);
    },
  ),
];

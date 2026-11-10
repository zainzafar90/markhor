import { settingRow } from "./settings-row-spec.ts";

export const BROWSER_MORE_ROWS = [
  settingRow(
    "browser",
    "Preview home address",
    "browser preview home start localhost port default address",
    async () => {
      const { saveHome } = await import("../../preview/prefs/preview-home-store.ts");
      const { deviceStorage } = await import("../device-storage.ts");

      return saveHome(deviceStorage(), null);
    },
  ),
];

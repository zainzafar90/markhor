import { settingRow } from "../settings-row-spec.ts";

export const BROWSER_MORE_ROWS = [
  settingRow(
    "browser",
    "Preview home address",
    "browser preview home start localhost port default address",
    async () => {
      const { saveHome } = await import("../../../preview/prefs/preview-home-store.ts");
      const { deviceStorage } = await import("../../device-storage.ts");

      return saveHome(deviceStorage(), null);
    },
  ),
  settingRow(
    "browser",
    "Open a lone server automatically",
    "browser preview auto open single dev server",
    async () => {
      const { loneHoldFlag } = await import("../../../preview/prefs/preview-flags.ts");

      return loneHoldFlag.set(false);
    },
  ),
  settingRow(
    "browser",
    "Open local links in the preview",
    "browser preview link target localhost new tab pane",
    async () => {
      const { linkInPaneFlag } = await import("../../../preview/prefs/preview-flags.ts");

      return linkInPaneFlag.set(false);
    },
  ),
  settingRow(
    "browser",
    "Search engine",
    "browser preview search engine address bar google duckduckgo bing brave kagi",
    async () => {
      const { saveSearchEngine } = await import("../../../preview/search/preview-search-store.ts");
      const { deviceStorage } = await import("../../device-storage.ts");

      return saveSearchEngine(deviceStorage(), "duckduckgo");
    },
  ),
];

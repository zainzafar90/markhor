import { settingRow } from "./settings-row-spec.ts";

export const APPEARANCE_ROWS = [
  settingRow("appearance", "Appearance", "theme light dark system mode", async () => {
    const { themeStore } = await import("../../theme/theme-store.ts");

    themeStore.choose({ kind: "system" });

    return !themeStore.state().unsaved;
  }),
  settingRow("appearance", "Colour theme", "color theme palette named"),
  settingRow("appearance", "Import a theme", "vs code colour theme file paste"),
  settingRow("appearance", "Roundness", "corners sharp soft round radius", async () => {
    const { setRoundness } = await import("../../theme/roundness-store.ts");

    return setRoundness("soft");
  }),
  settingRow("appearance", "Terminal font", "font family mono nerd", async () => {
    const { saveFamily } = await import("../../terminal/terminal-font-family.ts");

    return saveFamily("");
  }),
];

import { settingRow } from "./settings-row-spec.ts";

export const THEME_ROWS = [
  settingRow("appearance", "Design a theme", "theme editor custom colours export import json"),
  settingRow(
    "appearance",
    "Share a theme",
    "share publish theme every device server custom colours",
  ),
] as const;

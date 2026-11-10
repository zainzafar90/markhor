import { APPEARANCE_ROWS } from "./rows-appearance.ts";
import { FEEL_APPEARANCE_ROWS, FEEL_GENERAL_ROWS } from "./rows-feel.ts";
import { W17_ROWS } from "./rows-w17.ts";
import { DIFF_ROWS } from "./rows/rows-w22.ts";
import { REST_ROWS } from "./rows/rows-w23-settings.ts";
import { BROWSER_ROWS } from "./rows/rows-browser.ts";
import { BROWSER_MORE_ROWS } from "./rows/rows-browser-more.ts";
import { BROWSER_ZOOM_ROWS } from "./rows/rows-browser-zoom.ts";
import { W24_ROWS } from "./rows/rows-w24-settings.ts";
import { GENERAL_ROWS } from "./rows-general.ts";
import {
  NOTIFICATION_ROWS,
  OTHER_ROWS,
  SHORTCUT_ROWS,
  VOICE_ROWS,
  WORKTREE_ROWS,
} from "./rows-other.ts";
import { SIDEBAR_ROWS } from "./rows-sidebar.ts";
import { WEB_SIDEBAR_ROWS } from "./rows/rows-web-sidebar.ts";
import { THEME_ROWS } from "./rows-themes.ts";
import { TYPOGRAPHY_ROWS } from "./rows-typography.ts";
import type { SettingRow } from "./settings-row-spec.ts";
import type { SettingsSectionId } from "../page/settings-sections.ts";

export const SETTINGS_ROWS: readonly SettingRow[] = [
  ...GENERAL_ROWS,
  ...FEEL_GENERAL_ROWS,
  ...W17_ROWS,
  ...DIFF_ROWS,
  ...REST_ROWS,
  ...W24_ROWS,
  ...BROWSER_ROWS,
  ...BROWSER_MORE_ROWS,
  ...BROWSER_ZOOM_ROWS,
  ...SIDEBAR_ROWS,
  ...WEB_SIDEBAR_ROWS,
  ...APPEARANCE_ROWS,
  ...THEME_ROWS,
  ...FEEL_APPEARANCE_ROWS,
  ...TYPOGRAPHY_ROWS,
  ...NOTIFICATION_ROWS,
  ...VOICE_ROWS,
  ...SHORTCUT_ROWS,
  ...WORKTREE_ROWS,
  ...OTHER_ROWS,
];

export function rowsOf(section: SettingsSectionId): readonly SettingRow[] {
  return SETTINGS_ROWS.filter((row) => row.section === section);
}

export function canRestore(section: SettingsSectionId | null): boolean {
  return SETTINGS_ROWS.some(
    (row) => row.reset !== null && (section === null || row.section === section),
  );
}

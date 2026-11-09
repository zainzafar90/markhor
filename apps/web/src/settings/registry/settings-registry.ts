import { APPEARANCE_ROWS } from "./rows-appearance.ts";
import { GENERAL_ROWS } from "./rows-general.ts";
import {
  NOTIFICATION_ROWS,
  OTHER_ROWS,
  SHORTCUT_ROWS,
  VOICE_ROWS,
  WORKTREE_ROWS,
} from "./rows-other.ts";
import type { SettingRow } from "./settings-row-spec.ts";
import type { SettingsSectionId } from "../page/settings-sections.ts";

/* add a row to its section's file; nothing else */
export const SETTINGS_ROWS: readonly SettingRow[] = [
  ...GENERAL_ROWS,
  ...APPEARANCE_ROWS,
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

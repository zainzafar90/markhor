import type { SettingsSectionId } from "../page/settings-sections.ts";

/* true: saved; false: this device refused */
export type SettingReset = () => boolean | Promise<boolean>;

export type SettingRow = {
  readonly section: SettingsSectionId;
  readonly label: string;
  readonly keywords: string;
  readonly anchor: string;
  /* null: nothing to restore, or kept elsewhere */
  readonly reset: SettingReset | null;
};

/* the row title, as the DOM id suffix */
export function rowAnchor(label: string): string {
  return label
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "");
}

/* one line per row; label must equal the row's title */
export function settingRow(
  section: SettingsSectionId,
  label: string,
  keywords = "",
  reset: SettingReset | null = null,
): SettingRow {
  return { section, label, keywords, anchor: rowAnchor(label), reset };
}

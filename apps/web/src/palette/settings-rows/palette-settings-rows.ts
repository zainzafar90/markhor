import type { SettingRow } from "../../settings/registry/settings-row-spec.ts";
import { sectionOf } from "../../settings/page/settings-sections.ts";
import { paletteItem, type PaletteItem } from "../palette-item.ts";

export function settingItemKey(row: SettingRow): string {
  return `setting:${row.section}:${row.anchor}`;
}

/* one palette row per registered settings row */
export function settingRowItems(rows: readonly SettingRow[]): PaletteItem[] {
  return rows.map((row) =>
    paletteItem(
      settingItemKey(row),
      row.label,
      ["Settings", sectionOf(row.section).label],
      { kind: "setting", section: row.section, anchor: row.anchor },
      { keywords: row.keywords },
    ),
  );
}

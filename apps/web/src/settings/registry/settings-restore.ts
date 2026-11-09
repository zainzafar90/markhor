import type { SettingRow } from "./settings-row-spec.ts";

/* labels that would not reset; one failure never stops the rest */
export async function restoreRows(rows: readonly SettingRow[]): Promise<string[]> {
  const failed: string[] = [];

  for (const row of rows) {
    if (row.reset === null) {
      continue;
    }

    try {
      if (!(await row.reset())) {
        failed.push(row.label);
      }
    } catch (error) {
      console.warn("markhor: setting not restored", row.anchor, error);
      failed.push(row.label);
    }
  }

  return failed;
}

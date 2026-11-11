import type { ReactElement } from "react";

import { SettingsGroup, SettingsRow } from "../settings/page/settings-row.tsx";
import type { CollisionEnv } from "./shortcut-collision.ts";
import { fixedRows } from "./shortcut-fixed-rows.ts";
import { useGlobalRow } from "./shortcut-global-key.ts";

/* these cannot be rebound and count as taken */
export function ShortcutFixedList(props: {
  env: CollisionEnv;
  query: string;
}): ReactElement | null {
  const words = props.query
    .toLowerCase()
    .split(/\s+/)
    .filter((word) => word !== "");
  const global = useGlobalRow();
  const fixed: { label: string; shown: string; parts: string[] }[] = fixedRows(props.env);
  const all = global === null ? fixed : [...fixed, { ...global, parts: [global.shown] }];
  const rows = all.filter((row) =>
    words.every((word) => `${row.label} ${row.shown} fixed`.toLowerCase().includes(word)),
  );

  if (rows.length === 0) {
    return null;
  }

  return (
    <SettingsGroup title="Fixed keys">
      {rows.map((row) => (
        <SettingsRow key={row.label} title={row.label}>
          {row.parts.map((key) => (
            <kbd key={key} className="kbd">
              {key}
            </kbd>
          ))}
          <span className="shortcut-tag">Fixed</span>
        </SettingsRow>
      ))}
    </SettingsGroup>
  );
}

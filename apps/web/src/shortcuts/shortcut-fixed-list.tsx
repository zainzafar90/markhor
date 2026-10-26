import type { ReactElement } from "react";

import type { CollisionEnv } from "./shortcut-collision.ts";
import { fixedRows } from "./shortcut-fixed-rows.ts";

/* greyed: these cannot be rebound and count as taken */
export function ShortcutFixedList(props: {
  env: CollisionEnv;
  query: string;
}): ReactElement | null {
  const words = props.query
    .toLowerCase()
    .split(/\s+/)
    .filter((word) => word !== "");
  const rows = fixedRows(props.env).filter((row) =>
    words.every((word) => `${row.label} ${row.shown} fixed`.toLowerCase().includes(word)),
  );

  if (rows.length === 0) {
    return null;
  }

  return (
    <section aria-labelledby="shortcut-fixed-title" className="shortcut-group">
      <h3 id="shortcut-fixed-title" className="sidebar-section-title">
        Fixed keys
      </h3>
      <ul className="shortcut-fixed">
        {rows.map((row) => (
          <li key={row.label}>
            <span>{row.label}</span>
            <kbd className="kbd">{row.shown}</kbd>
            <span className="shortcut-tag">Fixed</span>
          </li>
        ))}
      </ul>
    </section>
  );
}

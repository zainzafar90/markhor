import type { ReactElement } from "react";

/* each side shows only when counted */
export function RowCounts(props: {
  added: number | null;
  removed: number | null;
}): ReactElement | null {
  const { added, removed } = props;

  if (added === null && removed === null) {
    return null;
  }

  return (
    <span className="tool-counts">
      {added !== null && <span className="tool-added">+{added}</span>}
      {removed !== null && <span className="tool-removed">−{removed}</span>}
    </span>
  );
}

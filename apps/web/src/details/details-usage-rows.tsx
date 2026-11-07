import type { ReactElement } from "react";

import type { TokenCounts } from "../contract/agent/usage-contract.ts";
import { usageRows } from "./context-format.ts";
import "./details-usage.css";

/* chat totals; agents report no window split */
export function DetailsUsageRows(props: { counts: TokenCounts | null }): ReactElement | null {
  const rows = usageRows(props.counts);

  if (rows.length === 0) {
    return null;
  }

  return (
    <>
      <p className="details-usage-caption">This chat</p>
      <dl className="details-usage" aria-label="Tokens used in this chat">
        {rows.map((row) => (
          <div key={row.label} className="details-usage-row">
            <dt>{row.label}</dt>
            <dd className="tabular">{row.value}</dd>
          </div>
        ))}
      </dl>
    </>
  );
}

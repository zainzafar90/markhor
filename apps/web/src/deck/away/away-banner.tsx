import type { ReactElement } from "react";

import { sinceLabel } from "./away-clock.ts";
import "./away-summary.css";

export function AwayBanner(props: { since: number }): ReactElement {
  return (
    <p className="away-banner">
      <span className="away-banner-rule" />
      <span className="away-banner-text">New since you left · {sinceLabel(props.since)}</span>
      <span className="away-banner-rule" />
    </p>
  );
}

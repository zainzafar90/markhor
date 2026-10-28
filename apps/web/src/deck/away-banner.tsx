import type { ReactElement } from "react";

import { sinceLabel } from "./away-clock.ts";
import { useAway } from "./away-store.ts";
import "./away-summary.css";

/* ponytail: a slim banner; the virtual transcript has no seam to split at */
export function AwayBanner(props: { conversationId: string }): ReactElement | null {
  const away = useAway();

  if (away.kind === "none" || !away.entries.some((entry) => entry.id === props.conversationId)) {
    return null;
  }

  return (
    <p className="away-banner">
      <span className="away-banner-rule" />
      <span className="away-banner-text">New since you left · {sinceLabel(away.since)}</span>
      <span className="away-banner-rule" />
    </p>
  );
}

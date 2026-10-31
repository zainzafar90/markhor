import type { ReactElement } from "react";

import { REASON_TAG, type AwayReason } from "./away-reason.ts";
import "./deck-away.css";

export function AwayTag(props: { reason: AwayReason }): ReactElement {
  return (
    <span className="deck-card-away">
      <span className="deck-away-dot" role="img" aria-label="Changed while you were away" />
      <span className="deck-away-tag">{REASON_TAG[props.reason]}</span>
    </span>
  );
}

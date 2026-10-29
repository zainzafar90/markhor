import type { ReactElement } from "react";

import "./deck-fail-reason.css";

export function DeckFailReason(props: { reason: string }): ReactElement {
  return (
    <span className="deck-fail-reason" title={props.reason}>
      {props.reason}
    </span>
  );
}

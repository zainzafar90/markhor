import type { ReactElement } from "react";

import "../../styles/transcript-tail.css";
import { StatusDots } from "./status-dots.tsx";

/* before the server accepts the send */
export function QueuedLine(): ReactElement {
  return (
    <div className="transcript-tail activity-line">
      <span className="visually-hidden" role="status">
        Queued
      </span>
      <div className="activity-row">
        <StatusDots />
        <span className="status-text status-muted" aria-hidden="true">
          Queued
        </span>
      </div>
    </div>
  );
}

import type { ReactElement } from "react";

import "../../styles/activity-line.css";

export function StatusDots(): ReactElement {
  return (
    <span className="status-dots" aria-hidden="true">
      <i />
      <i />
      <i />
    </span>
  );
}

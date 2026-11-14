import type { ReactElement } from "react";

import { StatusRing } from "../status/status-ring.tsx";
import "./background-tasks.css";

const LABEL = "Background tasks running";

export function BackgroundMark(): ReactElement {
  return (
    <span className="background-mark" role="img" aria-label={LABEL} title={LABEL}>
      <StatusRing status="working" decorative />
    </span>
  );
}

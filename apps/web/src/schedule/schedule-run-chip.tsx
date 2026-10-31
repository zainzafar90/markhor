import type { ReactElement } from "react";

import type { ScheduleRunView } from "../contract/schedule/schedule-run-contract.ts";
import { runChip } from "./schedule-run-text.ts";

export function ScheduleRunChip(props: { run: ScheduleRunView }): ReactElement {
  const chip = runChip(props.run);

  return (
    <span className="schedule-run-state">
      <span className={`status-chip schedule-chip schedule-chip-${chip.tone}`}>{chip.label}</span>
      {chip.reason && <span className="schedule-reason">{chip.reason}</span>}
    </span>
  );
}

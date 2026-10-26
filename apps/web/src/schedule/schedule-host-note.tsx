import type { ReactElement } from "react";

export function ScheduleHostNote(props: { envLabel: string }): ReactElement {
  return (
    <p className="form-hint schedule-host-note">
      Runs on {props.envLabel}. If that computer sleeps or is off, runs are late or missed; a server
      that stays on is steadier.
    </p>
  );
}

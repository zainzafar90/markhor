import { serverGroup } from "./bench-composer.ts";
import { scheduleGates, scheduleNotes } from "./bench-gates-schedule.ts";
import { runSchedule } from "./scenario-schedule.ts";

export const scheduleRun = serverGroup(
  "S42 scheduled tasks",
  ({ artifacts, sizes }) => runSchedule(artifacts, sizes.schedule),
  scheduleGates,
  scheduleNotes,
);

import { runOf, type Run } from "./bench-composer.ts";
import { sameForEveryEngine, type PerEngine } from "./bench-engine.ts";
import { scheduleGates, scheduleNotes } from "./bench-gates-schedule.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { runSchedule } from "./scenario-schedule.ts";

/* S42 talks to the server only, so one run stands for every engine */
export async function scheduleRun({
  lanes,
  artifacts,
  sizes,
}: GroupContext): Promise<PerEngine<Run>> {
  console.log("bench: S42 scheduled tasks");

  const result = await runSchedule(artifacts, sizes.schedule);

  return sameForEveryEngine(lanes, runOf(scheduleGates(result), scheduleNotes(result), result));
}

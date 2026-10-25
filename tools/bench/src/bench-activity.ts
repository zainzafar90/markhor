import type { Run } from "./bench-composer.ts";
import { eachEngine, type PerEngine } from "./bench-engine.ts";
import { activityGates, activityNotes, type ActivityResults } from "./bench-gates-activity.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { runActivity } from "./scenario-activity.ts";
import { runDerive } from "./scenario-activity-derive.ts";

/* S28 alone for activity-line work; the phase group still guards S3 and S8 */
export async function activityRun({ lanes, live, sizes }: GroupContext): Promise<PerEngine<Run>> {
  const derive = runDerive();
  const outcomes = await eachEngine(lanes, (browser) => {
    console.log("bench: S28 activity line, thinking and tools at 100 deltas/s");

    return runActivity(browser, live, sizes.activitySeconds);
  });
  const runs: PerEngine<Run> = new Map();

  for (const [engine, outcome] of outcomes) {
    if (!outcome.ok) {
      runs.set(engine, outcome);
      continue;
    }

    const results: ActivityResults = { ...outcome.value, derive };

    runs.set(engine, {
      ok: true,
      value: { gates: activityGates(results), own: [], notes: activityNotes(results), results },
    });
  }

  return runs;
}

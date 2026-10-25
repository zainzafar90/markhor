import type { Run } from "./bench-composer.ts";
import { eachEngine, type PerEngine } from "./bench-engine.ts";
import { layoutGates, layoutNotes } from "./bench-gates-layout.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { runResizeSweep } from "./scenario-resize-sweep.ts";

/* S17 alone for layout work; phase runs it too */
export function layoutRun({ lanes, live }: GroupContext): Promise<PerEngine<Run>> {
  return eachEngine(lanes, async (browser) => {
    console.log("bench: S17 resize sweep while streaming");

    const sweep = await runResizeSweep(browser, live);

    return { gates: layoutGates(sweep), own: [], notes: layoutNotes(sweep), results: { sweep } };
  });
}

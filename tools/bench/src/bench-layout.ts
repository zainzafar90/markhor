import type { Run } from "./bench-composer.ts";
import { eachEngine, type EngineBrowser, type PerEngine } from "./bench-engine.ts";
import { layoutGates, layoutNotes } from "./bench-gates-layout.ts";
import { withServer, type Artifacts } from "./bench-server.ts";
import { runResizeSweep } from "./scenario-resize-sweep.ts";

/* S17 alone for layout work; phase runs it too */
export function layoutRun(
  lanes: readonly EngineBrowser[],
  artifacts: Artifacts,
): Promise<PerEngine<Run>> {
  return withServer(artifacts, (server) =>
    eachEngine(lanes, async (browser) => {
      console.log("bench: S17 resize sweep while streaming");

      const sweep = await runResizeSweep(browser, server);

      return { gates: layoutGates(sweep), own: [], notes: layoutNotes(sweep), results: { sweep } };
    }),
  );
}

import { runOf, type Run } from "./bench-composer.ts";
import { sameForEveryEngine, type PerEngine } from "./bench-engine.ts";
import { checkpointGates, checkpointNotes } from "./bench-gates-checkpoints.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { runCheckpoints } from "./scenario-checkpoints.ts";

/* S19 needs no browser; each engine's side reads the same server numbers */
export async function checkpointsRun({
  lanes,
  artifacts,
  sizes,
}: GroupContext): Promise<PerEngine<Run>> {
  console.log("bench: S19 checkpoints");

  const results = await runCheckpoints(artifacts, {
    smallFiles: sizes.checkpointSmallFiles,
    largeFiles: sizes.mentionFiles,
    snapshotTurns: sizes.checkpointTurns,
    growthTurns: sizes.checkpointGrowthTurns,
  });

  return sameForEveryEngine(
    lanes,
    runOf(checkpointGates(results), checkpointNotes(results), results),
  );
}

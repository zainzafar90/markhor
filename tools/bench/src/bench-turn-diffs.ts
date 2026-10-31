import { runOf, type Run } from "./bench-composer.ts";
import { sameForEveryEngine, type PerEngine } from "./bench-engine.ts";
import { turnDiffGates, turnDiffNotes } from "./bench-gates-turn-diffs.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { runTurnDiffs } from "./scenario-turn-diffs.ts";

export async function turnDiffsRun({
  lanes,
  artifacts,
  sizes,
}: GroupContext): Promise<PerEngine<Run>> {
  console.log("bench: S22 turn diffs");

  const results = await runTurnDiffs(artifacts, {
    files: sizes.checkpointSmallFiles,
    turns: sizes.checkpointTurns,
    reads: sizes.gitReads,
  });

  return sameForEveryEngine(lanes, runOf(turnDiffGates(results), turnDiffNotes(results), results));
}

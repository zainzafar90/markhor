import type { Run } from "./bench-composer.ts";
import type { PerEngine } from "./bench-engine.ts";
import { turnDiffGates, turnDiffNotes } from "./bench-gates-turn-diffs.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { runTurnDiffs } from "./scenario-turn-diffs.ts";

/* S22 needs no browser; each engine's side reads the same server numbers */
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
  const run: Run = {
    gates: turnDiffGates(results),
    own: [],
    notes: turnDiffNotes(results),
    results,
  };
  const runs: PerEngine<Run> = new Map();

  for (const { engine } of lanes) {
    runs.set(engine, { ok: true, value: run });
  }

  return runs;
}

import { runOf, type Run } from "./bench-composer.ts";
import { sameForEveryEngine, type PerEngine } from "./bench-engine.ts";
import { rewindGates, rewindNotes } from "./bench-gates-rewind.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { runRewind } from "./scenario-rewind.ts";

export async function rewindRun({
  lanes,
  artifacts,
  sizes,
}: GroupContext): Promise<PerEngine<Run>> {
  console.log("bench: S20 rewind and fork");

  const results = await runRewind(artifacts, sizes.rewind);

  return sameForEveryEngine(lanes, runOf(rewindGates(results), rewindNotes(results), results));
}

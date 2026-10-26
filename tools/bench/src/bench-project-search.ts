import { runOf, type Run } from "./bench-composer.ts";
import { sameForEveryEngine, type PerEngine } from "./bench-engine.ts";
import { projectSearchGates, projectSearchNotes } from "./bench-gates-project-search.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { runProjectSearch } from "./scenario-project-search.ts";

const ABORTS = 5;

/* S26 needs no browser; each engine's side reads the same server numbers */
export async function projectSearchRun({
  lanes,
  artifacts,
  sizes,
}: GroupContext): Promise<PerEngine<Run>> {
  console.log("bench: S26 project search");

  const results = await runProjectSearch(artifacts, {
    files: sizes.mentionFiles,
    queries: sizes.searchQueries,
    aborts: ABORTS,
  });

  return sameForEveryEngine(
    lanes,
    runOf(projectSearchGates(results), projectSearchNotes(results), results),
  );
}

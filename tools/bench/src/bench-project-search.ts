import type { Run } from "./bench-composer.ts";
import type { PerEngine } from "./bench-engine.ts";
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
  const run: Run = {
    gates: projectSearchGates(results),
    own: [],
    notes: projectSearchNotes(results),
    results,
  };
  const runs: PerEngine<Run> = new Map();

  for (const { engine } of lanes) {
    runs.set(engine, { ok: true, value: run });
  }

  return runs;
}

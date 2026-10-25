import type { Run } from "./bench-composer.ts";
import type { PerEngine } from "./bench-engine.ts";
import { gitGates, gitNotes } from "./bench-gates-git.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { runGit } from "./scenario-git.ts";

/* S23 talks to the server only, so one run stands for every engine */
export async function gitRun({ lanes, artifacts, sizes }: GroupContext): Promise<PerEngine<Run>> {
  const result = await runGit(artifacts, {
    files: sizes.gitFiles,
    statusReads: sizes.gitReads,
    refreshes: sizes.gitRefreshes,
    actions: sizes.gitActions,
  });
  const runs: PerEngine<Run> = new Map();

  for (const { engine } of lanes) {
    runs.set(engine, {
      ok: true,
      value: { gates: gitGates(result), own: [], notes: gitNotes(result), results: result },
    });
  }

  return runs;
}

import { runOf, type Run } from "./bench-composer.ts";
import { sameForEveryEngine, type PerEngine } from "./bench-engine.ts";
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

  return sameForEveryEngine(lanes, runOf(gitGates(result), gitNotes(result), result));
}

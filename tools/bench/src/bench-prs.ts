import { join } from "node:path";

import { runOf, type Run } from "./bench-composer.ts";
import { sameForEveryEngine, type PerEngine } from "./bench-engine.ts";
import { REPO_ROOT } from "./bench-entry.ts";
import { prGates, prNotes } from "./bench-gates-prs.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { runPrs } from "./scenario-prs.ts";

const FAKE_GH = join(REPO_ROOT, "crates/server/tests/support/fake-gh.sh");
const COLD_READS = 5;

/* S29 talks to the server only, so one run stands for every engine */
export async function prsRun({ lanes, artifacts, sizes }: GroupContext): Promise<PerEngine<Run>> {
  console.log("bench: S29 pull requests");

  const result = await runPrs(artifacts, FAKE_GH, {
    reads: sizes.gitReads,
    coldReads: COLD_READS,
    hiddenSeconds: sizes.prs.hiddenSeconds,
    openMinutes: sizes.prs.openMinutes,
  });

  return sameForEveryEngine(lanes, runOf(prGates(result), prNotes(result), result));
}

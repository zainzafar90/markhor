import { join } from "node:path";

import { runOf, type Run } from "./bench-composer.ts";
import { sameForEveryEngine, type PerEngine } from "./bench-engine.ts";
import { REPO_ROOT } from "./bench-entry.ts";
import { prReviewGates, prReviewNotes } from "./bench-gates-pr-review.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { draftSaveRate, handoffTimes } from "./scenario-pr-review-client.ts";
import { runPrReview } from "./scenario-pr-review.ts";

const SUPPORT = join(REPO_ROOT, "crates/server/tests/support");

/* S30 talks to the server only, so one run stands for every engine */
export async function prReviewRun({
  lanes,
  artifacts,
  sizes,
}: GroupContext): Promise<PerEngine<Run>> {
  console.log("bench: S30 pull request review");

  const server = await runPrReview(
    artifacts,
    { gh: join(SUPPORT, "fake-gh.sh"), write: join(SUPPORT, "fake-gh-write.sh") },
    { reads: sizes.gitReads, idleSeconds: sizes.prs.hiddenSeconds },
  );
  const measured = { server, saves: await draftSaveRate(), handoff: await handoffTimes() };

  return sameForEveryEngine(
    lanes,
    runOf(prReviewGates(measured), prReviewNotes(measured), measured),
  );
}

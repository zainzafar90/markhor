import { analyseFirstLoad } from "./bench-rich-bundle.ts";
import { readChunkSizes } from "./bench-chunk-read.ts";
import { runOf, runsFrom, type Run } from "./bench-composer.ts";
import { eachEngine, type PerEngine } from "./bench-engine.ts";
import { onboardingGates, onboardingNotes } from "./bench-gates-onboarding.ts";
import { withMockBuild } from "./bench-web-build.ts";
import type { WebGroupContext } from "./bench-web-only.ts";
import { runOnboarding } from "./scenario-onboarding.ts";

const SAMPLES_FULL = 12;
const SAMPLES_QUICK = 5;

/* S57: first run on the mock app, and the lazy setup chunk from the build */
export async function onboardingRun({
  lanes,
  webDir,
  quick,
}: WebGroupContext): Promise<PerEngine<Run>> {
  console.log("bench: S57 onboarding, Welcome, the early scan, laziness and the chunk");

  const chunks = await readChunkSizes("onboarding-flow", webDir);
  const firstLoad = await analyseFirstLoad(webDir);
  const samples = quick ? SAMPLES_QUICK : SAMPLES_FULL;
  const measured = await withMockBuild((origin) =>
    eachEngine(lanes, (browser) => runOnboarding(browser, origin, samples)),
  );

  return runsFrom(lanes, measured, (page) => {
    const result = { page, chunks, firstLoadGzipBytes: firstLoad.totalGzipBytes };

    return runOf(onboardingGates(result), onboardingNotes(result), result);
  });
}

import type { Run } from "./bench-composer.ts";
import { eachEngine, type PerEngine } from "./bench-engine.ts";
import { richGates, richNotes } from "./bench-gates-rich-replies.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { analyseFirstLoad, lazyChunks } from "./bench-rich-bundle.ts";
import { drawRuns, scrollRuns, streamRuns } from "./scenario-rich-draws.ts";
import { formulaRuns, networkRuns } from "./scenario-rich-media.ts";
import type { RichResult } from "./scenario-rich-types.ts";

export async function richRepliesRun(context: GroupContext): Promise<PerEngine<Run>> {
  const { lanes, artifacts, sizes, live } = context;
  const bundle = await analyseFirstLoad(artifacts.webDir);
  const chunks = await lazyChunks(artifacts.webDir);

  return eachEngine(lanes, async (browser): Promise<Run> => {
    console.log("bench: S33 diagrams, 100 nodes");

    const draws = await drawRuns(browser, live, sizes.richDraws);

    console.log("bench: S33 formulas");

    const formulas = await formulaRuns(browser, live);

    console.log("bench: S33 stream above a diagram");

    const stream = await streamRuns(browser, live);

    console.log("bench: S33 scroll with 50 diagrams");

    const scroll = await scrollRuns(browser, live, sizes.scrollSeconds);

    console.log("bench: S33 remote images");

    const network = await networkRuns(browser, live);
    const results: RichResult = { bundle, draws, formulas, stream, scroll, network };

    return {
      gates: richGates(results),
      own: [],
      notes: richNotes(results, chunks),
      results,
    };
  });
}

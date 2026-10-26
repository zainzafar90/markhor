import type { Run } from "./bench-composer.ts";
import { eachEngine, type PerEngine } from "./bench-engine.ts";
import { dictationGates, dictationNotes } from "./bench-gates-dictation.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { runDictation } from "./scenario-dictation.ts";

/* S27: the page side of the mic; the Mac half is a manual run */
export async function dictationRun({ lanes, live, sizes }: GroupContext): Promise<PerEngine<Run>> {
  const outcomes = await eachEngine(lanes, (browser) => {
    console.log("bench: S27 dictation, hold-to-talk, 50 partials/s, typing with the mic");

    return runDictation(browser, live, {
      takes: sizes.dictationTakes,
      seconds: sizes.dictationSeconds,
      keystrokes: sizes.keystrokes,
    });
  });
  const runs: PerEngine<Run> = new Map();

  for (const [engine, outcome] of outcomes) {
    if (!outcome.ok) {
      runs.set(engine, outcome);
      continue;
    }

    const results = outcome.value;

    runs.set(engine, {
      ok: true,
      value: {
        gates: dictationGates(results, sizes.dictationTakes),
        own: [],
        notes: dictationNotes(results),
        results,
      },
    });
  }

  return runs;
}

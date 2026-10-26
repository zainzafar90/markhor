import { runOf, type Run } from "./bench-composer.ts";
import { sameForEveryEngine, type PerEngine } from "./bench-engine.ts";
import { fanOutGates, fanOutNotes } from "./bench-gates-fan-out.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { runFanOut } from "./scenario-fan-out.ts";

/* server only: one run serves every engine */
export async function fanOutRun({ lanes, artifacts }: GroupContext): Promise<PerEngine<Run>> {
  console.log("bench: S43 multi-model send");

  const result = await runFanOut(artifacts);

  return sameForEveryEngine(lanes, runOf(fanOutGates(result), fanOutNotes(result), result));
}

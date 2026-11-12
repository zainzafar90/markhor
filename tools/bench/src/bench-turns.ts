import { runOf, type Run } from "./bench-composer.ts";
import { eachEngine, type PerEngine } from "./bench-engine.ts";
import { turnsNotes } from "./bench-gates-turns.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { withServer } from "./bench-server.ts";
import { runTurns } from "./scenario-turns.ts";

/* a fresh server per engine, so each pays only its own turns */
export async function turnsRun({ lanes, artifacts, sizes }: GroupContext): Promise<PerEngine<Run>> {
  return eachEngine(lanes, (browser) =>
    withServer(artifacts, async (server): Promise<Run> => {
      console.log(`bench: S58 ${sizes.turns} turns, client and server CPU and memory`);

      const result = await runTurns(browser, server, sizes.turns);

      return runOf([], turnsNotes(result), result);
    }),
  );
}

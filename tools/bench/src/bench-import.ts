import type { Run } from "./bench-composer.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { eachEngine, type EngineBrowser, type PerEngine } from "./bench-engine.ts";
import { importGates, importNotes, type ImportResults } from "./bench-gates-import.ts";
import { startZenro, type Artifacts } from "./bench-server.ts";
import { runSessions } from "./scenario-sessions.ts";
import { runTodos } from "./scenario-todos.ts";

/* the spec's size, quick or not */
const SESSIONS_ON_DISK = 5_000;

/* S15 against real adapters once, S16 on each engine */
export async function importRun(
  lanes: readonly EngineBrowser[],
  artifacts: Artifacts,
): Promise<PerEngine<Run>> {
  console.log(`bench: S15 list and import with ${SESSIONS_ON_DISK} sessions on disk`);

  const sessions = await runSessions(artifacts.sessions, SESSIONS_ON_DISK);
  const todos = await withDataDir(async (dir) => {
    const server = await startZenro(artifacts, dir);

    try {
      return await eachEngine(lanes, (browser) => {
        console.log("bench: S16 50 snapshots of 100 items");

        return runTodos(browser, server);
      });
    } finally {
      await server.stop();
    }
  });
  const runs: PerEngine<Run> = new Map();

  for (const [engine, outcome] of todos) {
    if (!outcome.ok) {
      runs.set(engine, outcome);
      continue;
    }

    const results: ImportResults = { sessions, todos: outcome.value };

    runs.set(engine, {
      ok: true,
      value: { gates: importGates(results), own: [], notes: importNotes(results), results },
    });
  }

  return runs;
}

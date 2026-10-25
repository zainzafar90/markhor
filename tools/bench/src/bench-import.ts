import type { Browser } from "playwright";

import type { Run } from "./bench-composer.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { importGates, importNotes, type ImportResults } from "./bench-gates-import.ts";
import { startZenro, type Artifacts } from "./bench-server.ts";
import { runSessions } from "./scenario-sessions.ts";
import { runTodos } from "./scenario-todos.ts";

/* the spec's size, quick or not */
const SESSIONS_ON_DISK = 5_000;

/* S15 against real adapters, S16 in the browser */
export async function importRun(browser: Browser, artifacts: Artifacts): Promise<Run> {
  console.log(`bench: S15 list and import with ${SESSIONS_ON_DISK} sessions on disk`);

  const sessions = await runSessions(artifacts.sessions, SESSIONS_ON_DISK);
  const todos = await withDataDir(async (dir) => {
    const server = await startZenro(artifacts, dir);

    try {
      console.log("bench: S16 50 snapshots of 100 items");

      return await runTodos(browser, server);
    } finally {
      await server.stop();
    }
  });
  const results: ImportResults = { sessions, todos };

  return { gates: importGates(results), notes: importNotes(results), results };
}

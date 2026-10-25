import { resolve } from "node:path";
import { compareGroups } from "./bench-engine-runs.ts";
import { closeLanes, engineFlag, launchLanes } from "./bench-engine.ts";
import { importRun } from "./bench-import.ts";
import { logRows } from "./bench-report.ts";
import { findArtifacts } from "./bench-server.ts";

const ROOT = resolve(import.meta.dirname, "../../..");

/* S15 and S16 only, for quick import and to-do work */
async function main(): Promise<number> {
  const engines = [engineFlag(process.argv.slice(2))];
  const lanes = await launchLanes(engines);

  try {
    const { rows, notes } = compareGroups(engines, [await importRun(lanes, findArtifacts(ROOT))]);

    logRows(rows);

    for (const note of notes) {
      console.log(`note ${note.scenario} ${note.name}: ${note.chrome} / ${note.webkit}`);
    }

    return rows.every((row) => row.verdict !== "fail") ? 0 : 1;
  } finally {
    await closeLanes(lanes);
  }
}

main().then(
  (code) => {
    process.exitCode = code;
  },
  (error: unknown) => {
    console.error("bench-import failed:", error);
    process.exitCode = 2;
  },
);

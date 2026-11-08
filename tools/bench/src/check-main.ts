import { closeLanes, launchLanes, ENGINE_LABEL } from "./bench-engine.ts";
import { runMain } from "./bench-entry.ts";
import { withMockApp } from "./bench-web-only.ts";
import { cleanupDryRun } from "./check-cleanup-dry-run.ts";
import { runChecks, type Check, type CheckRow } from "./check-harness.ts";

/* wave 6 checks join this list */
const CHECKS: readonly Check[] = [cleanupDryRun];

async function main(): Promise<number> {
  const lanes = await launchLanes(["chromium"]);

  try {
    const rows: CheckRow[] = [];

    await withMockApp(async (origin) => {
      for (const { browser } of lanes) {
        rows.push(...(await runChecks(browser, origin, CHECKS)));
      }
    });

    for (const row of rows) {
      console.log(
        `${row.pass ? "pass" : "FAIL"} ${ENGINE_LABEL[row.engine]} ${row.name}: ${row.detail}`,
      );
    }

    return rows.every((row) => row.pass) ? 0 : 1;
  } finally {
    await closeLanes(lanes);
  }
}

runMain("check", main);

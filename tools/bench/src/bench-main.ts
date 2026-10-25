import { composerRun, type Run } from "./bench-composer.ts";
import { compareGroups } from "./bench-engine-runs.ts";
import {
  closeLanes,
  launchLanes,
  webkitBuild,
  type Engine,
  type EngineBrowser,
  type PerEngine,
} from "./bench-engine.ts";
import { REPO_ROOT, runMain } from "./bench-entry.ts";
import { importRun } from "./bench-import.ts";
import { machineInfo } from "./bench-machine.ts";
import { parseOptions } from "./bench-options.ts";
import { logRows, writeReport } from "./bench-report.ts";
import { phaseRuns } from "./bench-run-phase.ts";
import { findArtifacts } from "./bench-server.ts";

function versionOf(lanes: readonly EngineBrowser[], engine: Engine): string | null {
  const lane = lanes.find((candidate) => candidate.engine === engine);

  if (lane === undefined) {
    return null;
  }

  const version = lane.browser.version();

  return engine === "webkit" ? `${version} (${webkitBuild()})` : version;
}

async function main(): Promise<number> {
  const options = parseOptions(process.argv.slice(2));
  const artifacts = findArtifacts(REPO_ROOT);
  const startedAt = new Date();
  const lanes = await launchLanes(options.engines);

  try {
    const machine = await machineInfo(
      { chromium: versionOf(lanes, "chromium"), webkit: versionOf(lanes, "webkit") },
      REPO_ROOT,
    );
    const groups: PerEngine<Run>[] = options.composerOnly
      ? []
      : [await phaseRuns(lanes, artifacts, options.sizes), await importRun(lanes, artifacts)];

    groups.push(await composerRun(lanes, artifacts, options.sizes));

    const compared = compareGroups(options.engines, groups);
    const rows = compared.rows;
    const report = { startedAt, options, machine, ...compared };
    const [jsonPath, markdownPath] = await writeReport(REPO_ROOT, report);

    logRows(rows);

    console.log(`bench: wrote ${jsonPath} and ${markdownPath}`);

    return rows.some((row) => row.verdict === "fail") ? 1 : 0;
  } finally {
    await closeLanes(lanes);
  }
}

runMain("bench", main);

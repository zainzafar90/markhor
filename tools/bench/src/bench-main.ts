import { resolve } from "node:path";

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
import { machineInfo } from "./bench-machine.ts";
import { parseOptions } from "./bench-options.ts";
import { writeReport } from "./bench-report.ts";
import { phaseRuns } from "./bench-run-phase.ts";
import { findArtifacts } from "./bench-server.ts";

const ROOT = resolve(import.meta.dirname, "../../..");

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
  const artifacts = findArtifacts(ROOT);
  const startedAt = new Date();
  const lanes = await launchLanes(options.engines);

  try {
    const machine = await machineInfo(
      { chromium: versionOf(lanes, "chromium"), webkit: versionOf(lanes, "webkit") },
      ROOT,
    );
    const groups: PerEngine<Run>[] = options.composerOnly
      ? []
      : [await phaseRuns(lanes, artifacts, options.sizes)];

    groups.push(await composerRun(lanes, artifacts, options.sizes));

    const compared = compareGroups(options.engines, groups);
    const rows = compared.rows;
    const report = { startedAt, options, machine, ...compared };
    const [jsonPath, markdownPath] = await writeReport(ROOT, report);

    for (const row of rows) {
      console.log(`${row.verdict} ${row.scenario} ${row.name} (${row.why || row.target})`);
    }

    console.log(`bench: wrote ${jsonPath} and ${markdownPath}`);

    return rows.some((row) => row.verdict === "fail") ? 1 : 0;
  } finally {
    await closeLanes(lanes);
  }
}

main().then(
  (code) => {
    process.exitCode = code;
  },
  (error: unknown) => {
    console.error("bench failed:", error);
    process.exitCode = 2;
  },
);

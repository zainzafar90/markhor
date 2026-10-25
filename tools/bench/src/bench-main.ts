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
import { inputRun } from "./bench-input.ts";
import { layoutRun } from "./bench-layout.ts";
import { machineInfo } from "./bench-machine.ts";
import { parseOptions, type Group, type Sizes } from "./bench-options.ts";
import { logRows, writeReport } from "./bench-report.ts";
import { phaseRuns } from "./bench-run-phase.ts";
import { findArtifacts, type Artifacts } from "./bench-server.ts";

type GroupRun = (
  lanes: readonly EngineBrowser[],
  artifacts: Artifacts,
  sizes: Sizes,
) => Promise<PerEngine<Run>>;

const GROUP_RUNS: Record<Group, GroupRun> = {
  phase: phaseRuns,
  import: (lanes, artifacts) => importRun(lanes, artifacts),
  composer: composerRun,
  input: (lanes, artifacts) => inputRun(lanes, artifacts),
  layout: (lanes, artifacts) => layoutRun(lanes, artifacts),
};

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
    const groups: PerEngine<Run>[] = [];

    for (const group of options.groups) {
      groups.push(await GROUP_RUNS[group](lanes, artifacts, options.sizes));
    }

    const compared = compareGroups(options.engines, groups);
    const rows = compared.rows;
    const report = { startedAt, options, machine, ...compared };
    const written = await writeReport(REPO_ROOT, report);

    logRows(rows);

    console.log(`bench: wrote ${written.join(" and ")}`);

    return rows.some((row) => row.verdict === "fail") ? 1 : 0;
  } finally {
    await closeLanes(lanes);
  }
}

runMain("bench", main);

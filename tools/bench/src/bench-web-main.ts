import { join } from "node:path";

import type { Run } from "./bench-composer.ts";
import { compareGroups } from "./bench-engine-runs.ts";
import {
  closeLanes,
  launchLanes,
  webkitBuild,
  type Engine,
  type EngineBrowser,
  type PerEngine,
} from "./bench-engine.ts";
import { REPO_ROOT } from "./bench-entry.ts";
import { isWebGroup, type Group, type WebGroup } from "./bench-groups.ts";
import { machineInfo } from "./bench-machine.ts";
import type { BenchOptions } from "./bench-options.ts";
import { logRows, writeReport } from "./bench-report.ts";
import { onboardingRun } from "./bench-onboarding.ts";
import { shortcutsRun } from "./bench-shortcuts.ts";
import type { WebGroupContext } from "./bench-web-only.ts";

/* groups that need a browser and the web build, never a Markhor server */
const WEB_RUNS: Record<WebGroup, (context: WebGroupContext) => Promise<PerEngine<Run>>> = {
  shortcuts: shortcutsRun,
  onboarding: onboardingRun,
};

/* a web group runs on its own: it starts no server for the others */
export function isWebOnly(groups: readonly Group[]): boolean {
  const web = groups.filter(isWebGroup);

  if (web.length > 0 && web.length < groups.length) {
    throw new Error(`--group ${web.join(", ")} runs on its own, with no Markhor server`);
  }

  return web.length > 0;
}

function versionOf(lanes: readonly EngineBrowser[], engine: Engine): string | null {
  const lane = lanes.find((candidate) => candidate.engine === engine);

  if (lane === undefined) {
    return null;
  }

  const version = lane.browser.version();

  return engine === "webkit" ? `${version} (${webkitBuild()})` : version;
}

/* no release server: the build is only read for chunk sizes */
export async function mainWebOnly(options: BenchOptions): Promise<number> {
  const startedAt = new Date();
  const lanes = await launchLanes(options.engines);

  try {
    const machine = await machineInfo(
      { chromium: versionOf(lanes, "chromium"), webkit: versionOf(lanes, "webkit") },
      REPO_ROOT,
    );
    const context: WebGroupContext = {
      lanes,
      sizes: options.sizes,
      quick: options.quick,
      webDir: join(REPO_ROOT, "apps/web/dist"),
    };
    const runs: PerEngine<Run>[] = [];

    for (const group of options.groups.filter(isWebGroup)) {
      runs.push(await WEB_RUNS[group](context));
    }

    const compared = compareGroups(options.engines, runs);
    const written = await writeReport(REPO_ROOT, { startedAt, options, machine, ...compared });

    logRows(compared.rows);
    console.log(`bench: wrote ${written.join(" and ")}`);

    return compared.rows.some((row) => row.verdict === "fail") ? 1 : 0;
  } finally {
    await closeLanes(lanes);
  }
}

import { resolve } from "node:path";
import { chromium } from "playwright";

import { composerRun } from "./bench-composer.ts";
import { machineInfo } from "./bench-machine.ts";
import { parseOptions } from "./bench-options.ts";
import { writeReport } from "./bench-report.ts";
import { phaseRuns } from "./bench-run-phase.ts";
import { findArtifacts } from "./bench-server.ts";

const ROOT = resolve(import.meta.dirname, "../../..");

async function main(): Promise<number> {
  const options = parseOptions(process.argv.slice(2));
  const artifacts = findArtifacts(ROOT);
  const startedAt = new Date();
  const browser = await chromium.launch({ headless: true });

  try {
    const machine = await machineInfo(browser.version(), ROOT);
    const runs = options.composerOnly ? [] : [await phaseRuns(browser, artifacts, options.sizes)];

    runs.push(await composerRun(browser, artifacts, options.sizes));

    const gates = runs.flatMap((run) => run.gates);
    const notes = runs.flatMap((run) => run.notes);
    const results = Object.assign({}, ...runs.map((run) => run.results));
    const report = { startedAt, options, machine, gates, notes, results };
    const [jsonPath, markdownPath] = await writeReport(ROOT, report);
    const failed = gates.filter((gate) => !gate.pass);

    for (const gate of gates) {
      console.log(
        `${gate.pass ? "pass" : "FAIL"} ${gate.scenario} ${gate.name}: ${gate.measured} (${gate.target})`,
      );
    }

    console.log(`bench: wrote ${jsonPath} and ${markdownPath}`);

    return failed.length === 0 ? 0 : 1;
  } finally {
    await browser.close();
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

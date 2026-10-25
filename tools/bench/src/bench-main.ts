import { resolve } from "node:path";
import { chromium, type Browser } from "playwright";

import { openClient } from "./bench-browser.ts";
import { composerRun, type Run } from "./bench-composer.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { evaluateGates, type Results } from "./bench-gates.ts";
import { findScenarios } from "./bench-find-run.ts";
import { findAndStripGates, findNotes } from "./bench-gates-find.ts";
import { importRun } from "./bench-import.ts";
import { followGates } from "./bench-gates-follow.ts";
import { layoutGates } from "./bench-gates-layout.ts";
import { switchingGates } from "./bench-gates-switching.ts";
import { machineInfo } from "./bench-machine.ts";
import { describeRun } from "./bench-notes.ts";
import { parseOptions, type Sizes } from "./bench-options.ts";
import { writeReport } from "./bench-report.ts";
import { findArtifacts, seedHistory, startZenro, type Artifacts } from "./bench-server.ts";
import { runColdOpens } from "./scenario-cold-open.ts";
import { captureFirstPage, runOpen } from "./scenario-open.ts";
import { runPreloadedSwitches } from "./scenario-preload.ts";
import { runProbeCheck } from "./scenario-probe-check.ts";
import { runReflowFollow } from "./scenario-reflow-follow.ts";
import { runResizeSweep } from "./scenario-resize-sweep.ts";
import { runFollow } from "./scenario-follow.ts";
import { runScroll } from "./scenario-scroll.ts";
import { runSendFollow } from "./scenario-send-follow.ts";
import { runStreaming } from "./scenario-stream.ts";

const ROOT = resolve(import.meta.dirname, "../../..");

async function seededScenarios(browser: Browser, artifacts: Artifacts, sizes: Sizes) {
  return withDataDir(async (dir) => {
    console.log(`bench: seeding 2 chats x ${sizes.messages} messages`);

    const [first = "", second = ""] = await seedHistory(artifacts, dir, sizes.messages, 2);
    const server = await startZenro(artifacts, dir);

    try {
      const armed: { firstPage?: ReturnType<typeof captureFirstPage> } = {};
      const client = await openClient(browser, server, first, (page) => {
        armed.firstPage = captureFirstPage(page, first);
      });

      try {
        const firstPage = armed.firstPage;

        if (firstPage === undefined) {
          throw new Error("first page capture was not armed");
        }

        console.log("bench: S1 open and switch");
        const open = await runOpen(client, firstPage, [first, second], sizes.switches);

        console.log("bench: S2 scroll");
        const scroll = await runScroll(client, first, sizes.scrollBlocks, sizes.scrollSeconds);

        console.log("bench: S6 cold open");
        const cold = await runColdOpens(browser, server, first, sizes.coldOpens);

        const found = await findScenarios(browser, server, client, first, sizes);

        return { open, scroll, cold, ...found };
      } finally {
        await client.close();
      }
    } finally {
      await server.stop();
    }
  });
}

async function preloadScenario(browser: Browser, artifacts: Artifacts, sizes: Sizes) {
  return withDataDir(async (dir) => {
    console.log(`bench: seeding ${sizes.preloadChats} chats x ${sizes.preloadMessages} messages`);

    const ids = await seedHistory(artifacts, dir, sizes.preloadMessages, sizes.preloadChats);
    const server = await startZenro(artifacts, dir);

    try {
      const client = await openClient(browser, server, ids[0] ?? null);

      try {
        console.log("bench: S7 preloaded switches");

        return await runPreloadedSwitches(client, ids, sizes.preloadSwitches, sizes.hoverDwellMs);
      } finally {
        await client.close();
      }
    } finally {
      await server.stop();
    }
  });
}

async function streamingScenarios(browser: Browser, artifacts: Artifacts, sizes: Sizes) {
  return withDataDir(async (dir) => {
    const server = await startZenro(artifacts, dir);

    try {
      console.log("bench: S8 probe self-check");

      const probeCheck = await runProbeCheck(browser);

      console.log("bench: S8 follow while streaming");

      const follow = await runFollow(browser, server);

      console.log("bench: S8 follow right after send");

      const sendFollow = await runSendFollow(browser, server);

      console.log("bench: S8 follow while every row rewraps");

      const reflowFollow = await runReflowFollow(browser, server);

      console.log("bench: S17 resize sweep while streaming");

      const resizeSweep = await runResizeSweep(browser, server);

      console.log(`bench: S3-S5 streaming for ${sizes.streamSeconds} s`);

      return {
        follow,
        sendFollow,
        probeCheck,
        reflowFollow,
        resizeSweep,
        stream: await runStreaming(browser, server, sizes),
      };
    } finally {
      await server.stop();
    }
  });
}

/* S1 to S8, S13, S14 and S17 */
async function phaseRuns(browser: Browser, artifacts: Artifacts, sizes: Sizes): Promise<Run> {
  const seeded = await seededScenarios(browser, artifacts, sizes);
  const preload = await preloadScenario(browser, artifacts, sizes);
  const streaming = await streamingScenarios(browser, artifacts, sizes);
  const results: Results = { ...seeded, preload, ...streaming };
  const gates = [
    ...evaluateGates(results),
    ...switchingGates(results),
    ...followGates({
      follow: results.follow,
      sent: results.sendFollow,
      probe: results.probeCheck,
      reflow: results.reflowFollow,
    }),
    ...layoutGates(results.resizeSweep),
    ...findAndStripGates(results),
  ];

  return { gates, notes: [...describeRun(results), ...findNotes(results)], results };
}

async function main(): Promise<number> {
  const options = parseOptions(process.argv.slice(2));
  const artifacts = findArtifacts(ROOT);
  const startedAt = new Date();
  const browser = await chromium.launch({ headless: true });

  try {
    const machine = await machineInfo(browser.version(), ROOT);
    const runs = options.composerOnly ? [] : [await phaseRuns(browser, artifacts, options.sizes)];

    runs.push(await composerRun(browser, artifacts, options.sizes));

    if (!options.composerOnly) {
      runs.push(await importRun(browser, artifacts));
    }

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

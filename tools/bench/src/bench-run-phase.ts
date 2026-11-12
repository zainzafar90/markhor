import type { Browser, Page } from "playwright";

import {
  eachEngine,
  firstFailure,
  okLanes,
  type EngineBrowser,
  type PerEngine,
} from "./bench-engine.ts";
import { webkitChecks } from "./bench-run-checks.ts";
import { mainChunkGate } from "./bench-gates-main-chunk.ts";
import { analyseFirstLoad } from "./bench-rich-bundle.ts";
import { phaseGates } from "./bench-run-phase-gates.ts";
import { measureWebviewFootprint } from "./bench-webview-footprint.ts";

import { withClient } from "./bench-browser.ts";
import type { Run } from "./bench-composer.ts";
import { findScenarios } from "./bench-find-run.ts";
import type { Sizes } from "./bench-options.ts";
import { seedOf, type GroupContext } from "./bench-group-context.ts";
import { withServer, type MarkhorServer } from "./bench-server.ts";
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

async function seededOn(
  browser: Browser,
  server: MarkhorServer,
  ids: [string, string],
  sizes: Sizes,
) {
  const [first, second] = ids;
  const armed: { firstPage?: ReturnType<typeof captureFirstPage> } = {};
  const beforeGoto = (page: Page): void => {
    armed.firstPage = captureFirstPage(page, first);
  };

  return withClient(
    browser,
    server,
    first,
    async (client) => {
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
    },
    { beforeGoto },
  );
}

function seededScenarios(context: GroupContext) {
  const { lanes, sizes } = context;
  const { dir, ids } = seedOf(context, "history");
  const [first = "", second = ""] = ids;

  return withServer(
    context.artifacts,
    async (server) => {
      const runs = await eachEngine(lanes, (browser) =>
        seededOn(browser, server, [first, second], sizes),
      );

      /* 50k chat makes snapshot win the race */
      return { runs, checks: await webkitChecks(okLanes(lanes, runs), server, first) };
    },
    dir,
  );
}

function preloadScenario(context: GroupContext, lanes: readonly EngineBrowser[]) {
  const { sizes } = context;
  const { dir, ids } = seedOf(context, "preload");
  const preload = (server: MarkhorServer) =>
    eachEngine(lanes, (browser) =>
      withClient(browser, server, ids[0] ?? null, (client) => {
        console.log("bench: S7 preloaded switches");

        return runPreloadedSwitches(client, ids, sizes.preloadSwitches, sizes.hoverDwellMs);
      }),
    );

  return withServer(context.artifacts, preload, dir);
}

async function streamingOn(browser: Browser, server: MarkhorServer, sizes: Sizes) {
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
}

export async function phaseRuns(context: GroupContext): Promise<PerEngine<Run>> {
  const { lanes, live, sizes } = context;
  const seeded = await seededScenarios(context);
  const preload = await preloadScenario(context, okLanes(lanes, seeded.runs));
  const streamed = await eachEngine(okLanes(lanes, preload), (browser) =>
    streamingOn(browser, live, sizes),
  );
  const webview = await measureWebviewFootprint(live, sizes);
  const mainChunk = mainChunkGate(
    (await analyseFirstLoad(context.artifacts.webDir)).entryGzipBytes,
  );
  const runs: PerEngine<Run> = new Map();

  for (const { engine } of lanes) {
    const [one, two, three] = [seeded.runs.get(engine), preload.get(engine), streamed.get(engine)];

    if (!one?.ok || !two?.ok || !three?.ok) {
      runs.set(engine, firstFailure([one, two, three]));
      continue;
    }

    const run = phaseGates(engine, { ...one.value, preload: two.value, ...three.value }, webview);
    const own = engine === "webkit" ? [...run.own, ...seeded.checks] : run.own;

    runs.set(engine, { ok: true, value: { ...run, gates: [...run.gates, mainChunk], own } });
  }

  return runs;
}

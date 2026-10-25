import type { Browser } from "playwright";

import {
  eachEngine,
  firstFailure,
  okLanes,
  type EngineBrowser,
  type PerEngine,
} from "./bench-engine.ts";
import { webkitChecks } from "./bench-run-checks.ts";
import { phaseGates } from "./bench-run-phase-gates.ts";

import { openClient } from "./bench-browser.ts";
import type { Run } from "./bench-composer.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { findScenarios } from "./bench-find-run.ts";
import type { Sizes } from "./bench-options.ts";
import { seedHistory, startZenro, type Artifacts, type ZenroServer } from "./bench-server.ts";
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
  server: ZenroServer,
  ids: [string, string],
  sizes: Sizes,
) {
  const [first, second] = ids;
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
}

async function seededScenarios(
  lanes: readonly EngineBrowser[],
  artifacts: Artifacts,
  sizes: Sizes,
) {
  return withDataDir(async (dir) => {
    console.log(`bench: seeding 2 chats x ${sizes.messages} messages`);

    const [first = "", second = ""] = await seedHistory(artifacts, dir, sizes.messages, 2);
    const server = await startZenro(artifacts, dir);

    try {
      const runs = await eachEngine(lanes, (browser) =>
        seededOn(browser, server, [first, second], sizes),
      );

      /* the 50k chat makes the snapshot win the race */
      return { runs, checks: await webkitChecks(okLanes(lanes, runs), server, first) };
    } finally {
      await server.stop();
    }
  });
}

async function preloadScenario(
  lanes: readonly EngineBrowser[],
  artifacts: Artifacts,
  sizes: Sizes,
) {
  return withDataDir(async (dir) => {
    console.log(`bench: seeding ${sizes.preloadChats} chats x ${sizes.preloadMessages} messages`);

    const ids = await seedHistory(artifacts, dir, sizes.preloadMessages, sizes.preloadChats);
    const server = await startZenro(artifacts, dir);

    try {
      return await eachEngine(lanes, async (browser) => {
        const client = await openClient(browser, server, ids[0] ?? null);

        try {
          console.log("bench: S7 preloaded switches");

          return await runPreloadedSwitches(client, ids, sizes.preloadSwitches, sizes.hoverDwellMs);
        } finally {
          await client.close();
        }
      });
    } finally {
      await server.stop();
    }
  });
}

async function streamingOn(browser: Browser, server: ZenroServer, sizes: Sizes) {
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

async function streamingScenarios(
  lanes: readonly EngineBrowser[],
  artifacts: Artifacts,
  sizes: Sizes,
) {
  return withDataDir(async (dir) => {
    const server = await startZenro(artifacts, dir);

    try {
      return await eachEngine(lanes, (browser) => streamingOn(browser, server, sizes));
    } finally {
      await server.stop();
    }
  });
}

/* S1 to S8, S13, S14 and S17; each group's server serves every engine */
export async function phaseRuns(
  lanes: readonly EngineBrowser[],
  artifacts: Artifacts,
  sizes: Sizes,
): Promise<PerEngine<Run>> {
  const seeded = await seededScenarios(lanes, artifacts, sizes);
  const preload = await preloadScenario(okLanes(lanes, seeded.runs), artifacts, sizes);
  const streamed = await streamingScenarios(okLanes(lanes, preload), artifacts, sizes);
  const runs: PerEngine<Run> = new Map();

  for (const { engine } of lanes) {
    const [one, two, three] = [seeded.runs.get(engine), preload.get(engine), streamed.get(engine)];

    if (!one?.ok || !two?.ok || !three?.ok) {
      runs.set(engine, firstFailure([one, two, three]));
      continue;
    }

    const run = phaseGates(engine, { ...one.value, preload: two.value, ...three.value });
    const own = engine === "webkit" ? [...run.own, ...seeded.checks] : run.own;

    runs.set(engine, { ok: true, value: { ...run, own } });
  }

  return runs;
}

import { rm, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { call } from "./bench-api.ts";
import { sampleRssKib } from "./bench-server-rss.ts";
import type { Artifacts, MarkhorServer } from "./bench-server.ts";
import { repeat, sleep, timed } from "./bench-stats.ts";
import { BIG_FILES, CACHED_PRS, HEAD, type FakeGh } from "./scenario-prs-data.ts";
import { countLines, withFakeGhServer } from "./scenario-prs-server.ts";

const COLD_LATENCY_S = "0.3";
const POLL_MS = 120_000;

export type PrsSizes = {
  reads: number;
  coldReads: number;
  hiddenSeconds: number;
  /* 0 skips the open-pane trace */
  openMinutes: number;
};

export type PrsResult = {
  listWarmMs: number[];
  listColdMs: number[];
  detailWarmMs: number[];
  firstPatchMs: number[];
  hiddenCalls: number;
  hiddenSeconds: number;
  openCalls: number | null;
  openMinutes: number;
  rssGrowthKib: number;
};

export function callCount(gh: FakeGh): Promise<number> {
  return countLines(join(gh.state, "calls.log"));
}

async function measure(
  server: MarkhorServer,
  gh: FakeGh,
  project: string,
  sizes: PrsSizes,
): Promise<PrsResult> {
  const prs = `/v1/projects/${project}/prs`;
  const get = (tail: string) => call(server, "GET", `${prs}${tail}`);

  await get("");

  const listWarmMs = await repeat(sizes.reads, () => timed(() => get("")));

  await writeFile(join(gh.state, "latency"), COLD_LATENCY_S);

  const listColdMs = await repeat(sizes.coldReads, () => timed(() => get("?refresh=1")));

  await rm(join(gh.state, "latency"));
  await get("/1");

  const detailWarmMs = await repeat(sizes.reads, () => timed(() => get("/1")));

  await get(`/${BIG_FILES}`);

  const patch = `/${BIG_FILES}/patch?path=src%2Ff0.ts&head=${HEAD}`;
  const firstPatchMs = await repeat(sizes.reads, () => timed(() => get(patch)));
  const before = await sampleRssKib(server.pid);

  for (let number = 1; number <= CACHED_PRS; number += 1) {
    await get(`/${number}?refresh=1`);
  }

  const rssGrowthKib = (await sampleRssKib(server.pid)) - before;
  const idleFrom = await callCount(gh);

  await sleep(sizes.hiddenSeconds * 1_000);

  const hiddenCalls = (await callCount(gh)) - idleFrom;
  const openCalls = await openTrace(gh, get, sizes.openMinutes);

  return {
    listWarmMs,
    listColdMs,
    detailWarmMs,
    firstPatchMs,
    hiddenCalls,
    hiddenSeconds: sizes.hiddenSeconds,
    openCalls,
    openMinutes: sizes.openMinutes,
    rssGrowthKib,
  };
}

/* the pane's own schedule: one detail read, then checks every 2 minutes */
async function openTrace(
  gh: FakeGh,
  get: (tail: string) => Promise<unknown>,
  minutes: number,
): Promise<number | null> {
  if (minutes === 0) {
    return null;
  }

  const from = await callCount(gh);
  const end = Date.now() + minutes * 60_000;

  await get("/2?refresh=1");

  while (Date.now() + POLL_MS <= end) {
    await sleep(POLL_MS);
    await get("/2/checks");
  }

  await sleep(Math.max(0, end - Date.now()));

  return (await callCount(gh)) - from;
}

/* S29: server reads through a fake gh, 300 ms slow where cold matters */
export function runPrs(
  artifacts: Artifacts,
  fakeGhScript: string,
  sizes: PrsSizes,
): Promise<PrsResult> {
  return withFakeGhServer(artifacts, { gh: fakeGhScript }, ({ server, gh, project }) =>
    measure(server, gh, project, sizes),
  );
}

import { execFile } from "node:child_process";
import { mkdir, readFile, realpath, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";

import { call, uuidV7 } from "./bench-api.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { sampleRssKib } from "./bench-server-rss.ts";
import { withServer, type Artifacts, type ZenroServer } from "./bench-server.ts";
import { repeat, sleep, timed } from "./bench-stats.ts";
import { BIG_FILES, CACHED_PRS, HEAD, installFakeGh, type FakeGh } from "./scenario-prs-data.ts";

const run = promisify(execFile);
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

export async function callCount(gh: FakeGh): Promise<number> {
  const text = await readFile(join(gh.state, "calls.log"), "utf8").catch(() => "");

  return text.split("\n").filter((line) => line.length > 0).length;
}

/* gh names the repo from this remote */
export async function seedRepo(dir: string): Promise<string> {
  const git = (args: string[]) =>
    run("git", [
      "-C",
      dir,
      "-c",
      "user.name=Bench",
      "-c",
      "user.email=bench@zenro.invalid",
      ...args,
    ]);

  await mkdir(dir, { recursive: true });
  await writeFile(join(dir, "README.md"), "bench\n");
  await git(["init", "-q", "-b", "main"]);
  await git(["remote", "add", "origin", "https://github.com/zain/site.git"]);
  await git(["add", "-A"]);
  await git(["commit", "-q", "-m", "seed"]);

  return dir;
}

export async function openProject(server: ZenroServer, repo: string): Promise<string> {
  const id = uuidV7();

  await call(server, "POST", "/v1/projects/open", {
    project_id: id,
    path: repo,
    default_harness: "fake",
  });

  return id;
}

async function measure(
  server: ZenroServer,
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
export async function runPrs(
  artifacts: Artifacts,
  fakeGhScript: string,
  sizes: PrsSizes,
): Promise<PrsResult> {
  return withDataDir(async (dir) => {
    const root = await realpath(dir);
    const home = join(root, "home");
    const gh = await installFakeGh(root, fakeGhScript);
    const repo = await seedRepo(join(home, "site"));
    const env = {
      HOME: home,
      PATH: `${gh.bin}:${process.env.PATH ?? ""}`,
      FAKE_GH_DIR: gh.state,
    };

    await mkdir(join(root, "data"));

    return withServer(
      artifacts,
      async (server) => measure(server, gh, await openProject(server, repo), sizes),
      join(root, "data"),
      env,
    );
  });
}

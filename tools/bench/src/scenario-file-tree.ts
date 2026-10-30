import type { Page } from "playwright";

import type { BenchClient } from "./bench-browser.ts";
import { WIDE_FOLDER, type TreeRepo } from "./bench-file-tree-repo.ts";
import { repeat, sleep } from "./bench-stats.ts";
import {
  armTreePaint,
  treeBuildMs,
  treePaintResult,
  watchTreeTimers,
  type TreeArm,
} from "./page-file-tree.ts";
import type { KeyPaint } from "./page-probe.ts";

const IDLE_MS = 3_000;
const FILTER = 'input[aria-label="Filter files"]';
const FILE_CALL = /\/conversations\/[^/]+\/(files|file|image)(\?|$)/;
const QUERIES = ["pkg-12/mod-3/file-5", "wide f-19", "text 07 ts", "img png"];

export type FileTreeResult = {
  listed: number;
  buildMs: number | null;
  rowsMounted: number;
  /* heap after the tab painted, minus heap before it opened */
  treeBytes: number;
  expandMs: number[];
  filterMs: number[];
  textMs: number[];
  imageMs: number[];
  /* file calls and tree timers while the tab was closed */
  idleCallsBefore: number;
  idleCallsAfter: number;
  idleTimers: number;
};

async function treeRow(page: Page, title: string): Promise<string> {
  const row = `[role=treeitem]:has([title="${title}"])`;

  await page.locator(row).first().waitFor();

  return row;
}

/* one timed interaction: arm, act, read the paint */
async function sample(page: Page, arm: TreeArm, act: () => Promise<void>): Promise<KeyPaint> {
  await page.evaluate(armTreePaint, arm);
  await act();

  return page.evaluate(treePaintResult);
}

async function fileCalls(client: BenchClient, from: number): Promise<number> {
  await sleep(IDLE_MS);

  return client.meter.urlsBetween(from, Date.now()).filter((url) => FILE_CALL.test(url)).length;
}

async function expandRuns(page: Page, runs: number): Promise<number[]> {
  const folder = await treeRow(page, WIDE_FOLDER);
  const first = `${WIDE_FOLDER}/f-0000.ts`;

  return repeat(runs, async () => {
    const result = await sample(
      page,
      { event: "click", selector: folder, ready: { kind: "row", title: first } },
      () => page.click(folder),
    );

    await page.click(folder);
    await page.locator(`[role=treeitem] [title="${first}"]`).waitFor({ state: "detached" });

    return result.alignedMs;
  });
}

async function filterRuns(page: Page, runs: number): Promise<number[]> {
  const samples: number[] = [];

  await page.click(FILTER);

  for (let at = 0; samples.length < runs; at += 1) {
    const query = QUERIES[at % QUERIES.length] ?? "";

    await page.fill(FILTER, "");

    for (let length = 1; length <= query.length && samples.length < runs; length += 1) {
      const typed = query.slice(0, length);
      const result = await sample(
        page,
        { event: "input", selector: FILTER, ready: { kind: "query", query: typed } },
        () => page.keyboard.type(typed.slice(-1)),
      );

      samples.push(result.alignedMs);
    }
  }

  await page.fill(FILTER, "");

  return samples;
}

async function openRuns(
  page: Page,
  folder: string,
  paths: readonly string[],
  kind: "text" | "image",
): Promise<number[]> {
  await page.click(await treeRow(page, folder));

  const times: number[] = [];

  for (const path of paths) {
    const row = await treeRow(page, path);
    const result = await sample(
      page,
      { event: "click", selector: row, ready: { kind, path } },
      () => page.click(row),
    );

    times.push(result.rawMs);
  }

  await page.click(await treeRow(page, folder));

  return times;
}

/* S31 in one chat on the 25,000-file repo */
export async function runFileTree(
  client: BenchClient,
  repo: TreeRepo,
  samples: number,
): Promise<FileTreeResult> {
  const { page } = client;

  await page.context().addInitScript(watchTreeTimers);
  await page.reload();
  await client.waitConnected();

  const idleCallsBefore = await fileCalls(client, Date.now());
  const heapBefore = await client.memoryBytes();

  await page.getByRole("button", { name: "Files", exact: true }).click();
  await treeRow(page, WIDE_FOLDER);

  const treeBytes = (await client.memoryBytes()) - heapBefore;
  const buildMs = await page.evaluate(treeBuildMs);
  const rowsMounted = await page.locator("[role=treeitem]").count();
  const expandMs = await expandRuns(page, samples);
  const filterMs = await filterRuns(page, samples * 3);
  const textMs = await openRuns(page, "docs", repo.texts, "text");
  const imageMs = await openRuns(page, "assets", repo.images, "image");

  await page.getByRole("button", { name: "← Session" }).click();
  await page.locator("[role=tree]").waitFor({ state: "detached" });

  const timersBefore = await page.evaluate(() => window.markhorTreeTimers ?? 0);
  const idleCallsAfter = await fileCalls(client, Date.now());
  const timersAfter = await page.evaluate(() => window.markhorTreeTimers ?? 0);

  return {
    listed: repo.listed,
    buildMs,
    rowsMounted,
    treeBytes,
    expandMs,
    filterMs,
    textMs,
    imageMs,
    idleCallsBefore,
    idleCallsAfter,
    idleTimers: timersAfter - timersBefore,
  };
}

import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import type { Page } from "playwright";

import type { BenchClient } from "./bench-browser.ts";
import type { EditorRepo } from "./bench-file-editor-repo.ts";
import { repeat, sleep } from "./bench-stats.ts";
import { lastSaveMs, watchEditorTimers } from "./page-file-editor.ts";
import { closeEditor, EDIT, openRow, sample, SAVE } from "./scenario-file-editor-steps.ts";

const IDLE_MS = 3_000;
const SETTLE_MS = 1_000;
const FILE_CALL = /\/conversations\/[^/]+\/(files|file|image)(\?|$)/;

export type FileEditorResult = {
  codeBeforeEdit: number;
  codeAfterEdit: number;
  openMs: number[];
  keyBigMs: number[];
  keyRichMs: number[];
  /* request → response of the 100 KiB save */
  saveServerMs: number[];
  saveShownMs: number[];
  raced: number;
  conflicts: number;
  kept: number;
  idleCalls: number;
  idleTimers: number;
};

async function keyRuns(page: Page, path: string, runs: number): Promise<number[]> {
  await openRow(page, path);
  await page.click(EDIT);
  await page.locator(".fe-input").waitFor();
  await page.click(".fe-input");
  await page.keyboard.press("Control+End");

  const times = await repeat(runs, async () => {
    const result = await sample(page, { kind: "key" }, () => page.keyboard.type("x"));

    return result.alignedMs;
  });

  await closeEditor(page);

  return times;
}

async function openRuns(client: BenchClient, path: string, runs: number): Promise<number[]> {
  const { page } = client;

  return repeat(runs, async () => {
    await page.reload();
    await client.waitConnected();
    await page.getByRole("button", { name: "Files", exact: true }).click();
    await openRow(page, path);

    const result = await sample(page, { kind: "open" }, () => page.click(EDIT));

    await closeEditor(page);

    return result.rawMs;
  });
}

async function saveRuns(page: Page, path: string, runs: number) {
  await openRow(page, path);
  await page.click(EDIT);
  await page.locator(".fe-input").waitFor();
  await page.click(".fe-input");

  const server: number[] = [];
  const shown = await repeat(runs, async () => {
    await page.focus(".fe-input");
    await page.keyboard.type("y");

    const start = Date.now();

    await page.click(SAVE);
    await page.getByText("Saved", { exact: true }).waitFor();

    const elapsed = Date.now() - start;

    server.push((await page.evaluate(lastSaveMs)) ?? Number.POSITIVE_INFINITY);
    await page.getByText("Saved", { exact: true }).waitFor({ state: "detached" });

    return elapsed;
  });

  await closeEditor(page);

  return { server, shown };
}

async function raceRuns(page: Page, repo: EditorRepo) {
  let conflicts = 0;
  let kept = 0;

  for (const [at, path] of repo.races.entries()) {
    const other = `export const agent = ${at};\n`;

    await openRow(page, path);
    await page.click(EDIT);
    await page.click(".fe-input");
    await page.keyboard.type("mine");
    await writeFile(join(repo.dir, path), other);
    await page.click(SAVE);
    await page.getByRole("alert").filter({ hasText: "changed on disk" }).first().waitFor();

    conflicts += 1;
    kept += (await readFile(join(repo.dir, path), "utf8")) === other ? 1 : 0;

    await closeEditor(page);
  }

  return { conflicts, kept };
}

export async function runFileEditor(
  client: BenchClient,
  repo: EditorRepo,
  samples: number,
): Promise<FileEditorResult> {
  const { page } = client;

  await page.context().addInitScript(watchEditorTimers);
  await page.reload();
  await client.waitConnected();
  await page.getByRole("button", { name: "Files", exact: true }).click();

  const browsing = Date.now();

  await openRow(page, repo.mid);
  await sleep(SETTLE_MS);

  const codeBeforeEdit = client.meter.bytesFor("file-editor", browsing, Date.now());

  await page.click(EDIT);
  await page.locator(".fe-input").waitFor();
  await sleep(SETTLE_MS);

  const codeAfterEdit = client.meter.bytesFor("file-editor", browsing, Date.now());
  const idleFrom = Date.now();
  const timersBefore = await page.evaluate(() => window.markhorEditorTimers ?? 0);

  await sleep(IDLE_MS);

  const idleCalls = client.meter
    .urlsBetween(idleFrom, Date.now())
    .filter((url) => FILE_CALL.test(url)).length;
  const idleTimers = (await page.evaluate(() => window.markhorEditorTimers ?? 0)) - timersBefore;

  await closeEditor(page);

  const openMs = await openRuns(client, repo.mid, Math.min(samples, 5));
  const keyBigMs = await keyRuns(page, repo.big, samples * 3);
  const keyRichMs = await keyRuns(page, repo.rich, samples * 3);
  const { server, shown } = await saveRuns(page, repo.mid, samples);
  const race = await raceRuns(page, repo);

  return {
    codeBeforeEdit,
    codeAfterEdit,
    openMs,
    keyBigMs,
    keyRichMs,
    saveServerMs: server,
    saveShownMs: shown,
    raced: repo.races.length,
    conflicts: race.conflicts,
    kept: race.kept,
    idleCalls,
    idleTimers,
  };
}

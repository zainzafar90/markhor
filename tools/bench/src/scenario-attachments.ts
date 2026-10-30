import type { Browser, Page } from "playwright";

import { createConversation } from "./bench-api.ts";
import { withClient } from "./bench-browser.ts";
import { MIB } from "./bench-gate-builders.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { repeat, sleep } from "./bench-stats.ts";
import { addFileInPage, type AddTimes, type FileSpec } from "./page-attachments.ts";
import type { LongTask } from "./page-probe.ts";

const PNG_RUNS = 10;
const JPEG_RUNS = 3;
const UPLOAD_RUNS = 5;
/* about 3 MB of random pixels */
const PNG: FileSpec = {
  kind: "png",
  name: "screen.png",
  width: 1200,
  height: 860,
  noiseWidth: 1200,
};
/* 12 MP, about 4.8 MB like an iPhone photo */
const JPEG: FileSpec = {
  kind: "jpeg",
  name: "photo.jpg",
  width: 4000,
  height: 3000,
  noiseWidth: 1000,
};
const UPLOAD: FileSpec = { kind: "bytes", name: "build.bin", size: 10 * MIB };
const TILE = '[data-testid="attachment-tile"]';
/* the longtask entry lands after the task */
const LONG_TASK_SETTLE_MS = 200;

/* longTasks: main-thread tasks from add to thumbnail */
export type AddRun = AddTimes & { longTasks: LongTask[] };

export type AttachmentsResult = { png: AddRun[]; jpeg: AddRun[]; upload: AddRun[] };

async function longTasksBetween(page: Page, from: number, to: number): Promise<LongTask[]> {
  await sleep(LONG_TASK_SETTLE_MS);

  const tasks = await page.evaluate(() => window.markhorBench?.longTasks ?? []);

  return tasks.filter((task) => task.start + task.duration >= from && task.start <= to);
}

async function addOnce(page: Page, spec: FileSpec): Promise<AddRun> {
  const times = await page.evaluate(addFileInPage, spec);
  const windowEnd = times.thumbnailAt ?? times.readyAt;
  const longTasks = await longTasksBetween(page, times.dispatchedAt, windowEnd);

  await page.click(".attachment-tile-remove");
  await page.locator(TILE).waitFor({ state: "detached" });

  return { ...times, longTasks };
}

/* S10a–c in the web app, files built in the page */
export async function runAttachments(
  browser: Browser,
  server: MarkhorServer,
): Promise<AttachmentsResult> {
  const conversation = await createConversation(server, "Attachments chat");

  return withClient(browser, server, conversation, async (client) => {
    const { page } = client;

    await page.locator('[data-testid="attachment-input"]').waitFor({ state: "attached" });

    const png = await repeat(PNG_RUNS, () => addOnce(page, PNG));
    const jpeg = await repeat(JPEG_RUNS, () => addOnce(page, JPEG));
    const upload = await repeat(UPLOAD_RUNS, () => addOnce(page, UPLOAD));

    return { png, jpeg, upload };
  });
}

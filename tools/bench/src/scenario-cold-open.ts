import type { Browser, Page } from "playwright";

import type { ZenroServer } from "./bench-server.ts";
import { sleep } from "./bench-stats.ts";
import { installFirstRowsProbe, type FirstRows } from "./page-first-rows.ts";

const PAINT_TIMEOUT_MS = 15_000;
/* lets the IndexedDB write commit before reloading */
export const SNAPSHOT_SETTLE_MS = 500;

export type ColdOpenResult = {
  runs: number;
  withoutSnapshotMs: number[];
  withSnapshotMs: number[];
  snapshotPhases: string[];
};

/* needs installFirstRowsProbe as an init script */
export async function firstRows(
  page: Page,
  url: string,
  timeoutMs: number = PAINT_TIMEOUT_MS,
): Promise<FirstRows> {
  await page.goto(url);
  await page.waitForFunction(() => window.zenroFirstRows !== undefined, null, {
    timeout: timeoutMs,
  });

  const rows = await page.evaluate(() => window.zenroFirstRows);

  if (rows === undefined) {
    throw new Error(`first rows probe reported nothing for ${url}`);
  }

  return rows;
}

/* S6: a fresh browser opens the chat, then reopens it */
export async function runColdOpens(
  browser: Browser,
  server: ZenroServer,
  conversationId: string,
  runs: number,
): Promise<ColdOpenResult> {
  const result: ColdOpenResult = {
    runs,
    withoutSnapshotMs: [],
    withSnapshotMs: [],
    snapshotPhases: [],
  };
  const chat = `${server.origin}/?c=${conversationId}`;

  for (let run = 0; run < runs; run += 1) {
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 } });

    try {
      await context.addInitScript(installFirstRowsProbe);

      const page = await context.newPage();
      const cold = await firstRows(page, `${chat}#token=${server.token}`);

      await page.locator('.transcript[data-phase="ready"]').waitFor({ timeout: PAINT_TIMEOUT_MS });
      await sleep(SNAPSHOT_SETTLE_MS);

      const cached = await firstRows(page, chat);

      result.withoutSnapshotMs.push(cold.ms);
      result.withSnapshotMs.push(cached.ms);
      result.snapshotPhases.push(cached.phase);
    } finally {
      await context.close();
    }
  }

  return result;
}

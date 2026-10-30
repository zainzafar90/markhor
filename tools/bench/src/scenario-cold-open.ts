import type { Browser, Page } from "playwright";

import { startCutProxy } from "./bench-proxy.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { repeat, sleep } from "./bench-stats.ts";
import { installFirstRowsProbe, type FirstRows } from "./page-first-rows.ts";

const PAINT_TIMEOUT_MS = 15_000;
/* lets the IndexedDB write commit before reloading */
export const SNAPSHOT_SETTLE_MS = 500;
/* a phone's round trip; localhost always beats IndexedDB */
const PHONE_LATENCY_MS = 80;

export type ColdOpenResult = {
  runs: number;
  withoutSnapshotMs: number[];
  withSnapshotMs: number[];
  /* reopens behind PHONE_LATENCY_MS, not the timed ones */
  snapshotPhases: string[];
};

/* needs installFirstRowsProbe as an init script */
export async function firstRows(
  page: Page,
  url: string,
  timeoutMs: number = PAINT_TIMEOUT_MS,
): Promise<FirstRows> {
  await page.goto(url);
  await page.waitForFunction(() => window.markhorFirstRows !== undefined, null, {
    timeout: timeoutMs,
  });

  const rows = await page.evaluate(() => window.markhorFirstRows);

  if (rows === undefined) {
    throw new Error(`first rows probe reported nothing for ${url}`);
  }

  return rows;
}

/* a fresh browser opens the chat, then reopens it */
async function openAndReopen(
  browser: Browser,
  server: MarkhorServer,
  conversationId: string,
): Promise<{ cold: FirstRows; cached: FirstRows }> {
  const chat = `${server.origin}/?c=${conversationId}`;
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 } });

  try {
    await context.addInitScript(installFirstRowsProbe);

    const page = await context.newPage();
    const cold = await firstRows(page, `${chat}#token=${server.token}`);

    await page.locator('.transcript[data-phase="ready"]').waitFor({ timeout: PAINT_TIMEOUT_MS });
    await sleep(SNAPSHOT_SETTLE_MS);

    return { cold, cached: await firstRows(page, chat) };
  } finally {
    await context.close();
  }
}

async function behindPhoneLatency(
  browser: Browser,
  server: MarkhorServer,
  conversationId: string,
): Promise<FirstRows> {
  const proxy = await startCutProxy(server, PHONE_LATENCY_MS);

  try {
    return (await openAndReopen(browser, proxy.server, conversationId)).cached;
  } finally {
    await proxy.close();
  }
}

/* S6: timed straight from the server; snapshot use behind latency */
export async function runColdOpens(
  browser: Browser,
  server: MarkhorServer,
  conversationId: string,
  runs: number,
): Promise<ColdOpenResult> {
  const timed = await repeat(runs, () => openAndReopen(browser, server, conversationId));
  const raced = await repeat(runs, () => behindPhoneLatency(browser, server, conversationId));

  return {
    runs,
    withoutSnapshotMs: timed.map((run) => run.cold.ms),
    withSnapshotMs: timed.map((run) => run.cached.ms),
    snapshotPhases: raced.map((rows) => rows.phase),
  };
}

import type { Browser, Page } from "playwright";

import { sendText } from "./bench-api.ts";
import { newPid, webContentPids } from "./bench-engine-memory.ts";
import type { ZenroServer } from "./bench-server.ts";
import { sleep } from "./bench-stats.ts";
import { installFirstRowsProbe } from "./page-first-rows.ts";

const TIMEOUT_MS = 30_000;
/* lets the IndexedDB snapshot write commit */
const SNAPSHOT_SETTLE_MS = 500;
const STREAM = "[fake:stream=10@80]";

export type CrashReopen = { ms: number; phase: string; reconnected: boolean };

async function firstRows(page: Page, url: string): Promise<{ ms: number; phase: string }> {
  await page.goto(url);
  await page.waitForFunction(() => window.zenroFirstRows !== undefined, null, {
    timeout: TIMEOUT_MS,
  });

  const rows = await page.evaluate(() => window.zenroFirstRows);

  if (rows === undefined) {
    throw new Error("first rows probe reported nothing after the crash");
  }

  return rows;
}

/* B8: kill WebKit's content process mid-stream, then reopen */
export async function runCrashReopen(
  webkit: Browser,
  server: ZenroServer,
  chat: string,
): Promise<CrashReopen> {
  const url = `${server.origin}/?c=${chat}#token=${server.token}`;
  const context = await webkit.newContext({ viewport: { width: 1280, height: 800 } });

  try {
    await context.addInitScript(installFirstRowsProbe);

    const before = await webContentPids();
    const page = await context.newPage();
    const pid = newPid(before, await webContentPids());

    await sendText(server, chat, `Crash chat ${STREAM}`);
    await page.goto(url);
    await page.locator('.transcript[data-phase="ready"] .assistant-text').last().waitFor({
      timeout: TIMEOUT_MS,
    });
    await sleep(SNAPSHOT_SETTLE_MS);

    const crashed = page.waitForEvent("crash", { timeout: TIMEOUT_MS });

    process.kill(pid, "SIGKILL");
    await crashed;

    const reopened = await context.newPage();
    /* the token is stored; S6 reopens without it too */
    const rows = await firstRows(reopened, `${server.origin}/?c=${chat}`);
    const reconnected = await reopened
      .locator('[data-connection="connected"]')
      .waitFor({ timeout: TIMEOUT_MS })
      .then(
        () => true,
        () => false,
      );

    return { ...rows, reconnected };
  } finally {
    await context.close();
  }
}

import type { Browser } from "playwright";

import { sendText } from "./bench-api.ts";
import { newPid, webContentPids } from "./bench-engine-memory.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { failureOf, sleep } from "./bench-stats.ts";
import { installFirstRowsProbe } from "./page-first-rows.ts";
import { firstRows, SNAPSHOT_SETTLE_MS } from "./scenario-cold-open.ts";

const TIMEOUT_MS = 30_000;
const STREAM = "[fake:stream=10@80]";

/* reconnectError: null once connected */
export type CrashReopen = { ms: number; phase: string; reconnectError: string | null };

/* B8: kill WebKit's content process mid-stream, then reopen */
export async function runCrashReopen(
  webkit: Browser,
  server: MarkhorServer,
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
    const rows = await firstRows(reopened, `${server.origin}/?c=${chat}`, TIMEOUT_MS);
    const reconnectError = await failureOf(
      reopened.locator('[data-connection="connected"]').waitFor({ timeout: TIMEOUT_MS }),
    );

    return { ...rows, reconnectError };
  } finally {
    await context.close();
  }
}

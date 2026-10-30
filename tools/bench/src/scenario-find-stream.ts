import type { Browser, Page } from "playwright";

import { createConversation, sendText, waitIdle } from "./bench-api.ts";
import { longTasksSince, withClient } from "./bench-browser.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { sleep } from "./bench-stats.ts";
import { openChatInPage } from "./page-actions.ts";
import type { LongTask } from "./page-probe.ts";
import { watchRowsInPage } from "./page-row.ts";
import { watchStripInPage } from "./page-strip.ts";
import { typeQuery } from "./scenario-find.ts";
import { WIDE } from "./scenario-strip.ts";

const IDLE_TIMEOUT_MS = 60_000;
/* the stream's prompt is a new turn; its mark lands first */
const MARK_SETTLE_MS = 2_000;
/* a word the fake stream repeats */
const STREAMED_WORD = "queue";
/* the chat summary lands after the stream starts */
const LATE_SUMMARY_MS = 3_500;

export type FindStreamResult = {
  seconds: number;
  paintMs: number[];
  stripRenders: number;
  /* renders that changed no mark: per-token work */
  stripIdleRenders: number;
  /* S21: message-row renders, and those that changed no time label */
  rowRenders: number;
  rowIdleRenders: number;
  totalBefore: number;
  totalAfter: number;
  leftBottom: boolean;
  longTasks: LongTask[];
};

function delaySummary(page: Page): void {
  void page.route("**/v1/conversations", async (route) => {
    await sleep(LATE_SUMMARY_MS);
    await route.continue();
  });
}

function idle(server: MarkhorServer, id: string): Promise<void> {
  return waitIdle(server, [id], IDLE_TIMEOUT_MS, "the chat to go idle");
}

function total(text: string | null): number {
  return Number((text ?? "").split("/")[1] ?? Number.NaN);
}

/* S13/S14 under S3: find open, strip shown, a matching stream */
export async function runFindStream(
  browser: Browser,
  server: MarkhorServer,
  seconds: number,
): Promise<FindStreamResult> {
  const id = await createConversation(server, "Find while streaming");

  for (const text of ["first queue question", "second queue question"]) {
    await sendText(server, id, text);
    await idle(server, id);
  }

  return withClient(
    browser,
    server,
    id,
    async (client) => {
      const { page } = client;
      const count = page.locator(".find-count [aria-hidden]");

      await page.evaluate(openChatInPage, { conversationId: id, click: false });
      await typeQuery(client, STREAMED_WORD);

      const totalBefore = total(await count.textContent());

      await sendText(server, id, `${STREAMED_WORD} [fake:stream=${seconds}@80]`);
      await sleep(MARK_SETTLE_MS);
      await page.evaluate(() => window.markhorBench?.reset());

      await page.evaluate(watchStripInPage);
      await page.evaluate(watchRowsInPage);

      const startedAt = await page.evaluate(() => performance.now());

      await idle(server, id);

      const watch = await page.evaluate(() => window.markhorStripWatch);
      const renders = watch?.renders ?? Number.NaN;
      const rows = await page.evaluate(() => window.markhorRowWatch);

      return {
        seconds,
        paintMs: await page.evaluate(() => window.markhorBench?.paintMs.slice() ?? []),
        stripRenders: renders,
        stripIdleRenders: Math.max(0, renders - (watch?.markChanges ?? 0)),
        rowRenders: rows?.renders ?? Number.NaN,
        rowIdleRenders: Math.max(0, (rows?.renders ?? Number.NaN) - (rows?.labelChanges ?? 0)),
        totalBefore,
        totalAfter: total(await count.textContent()),
        leftBottom: await page.evaluate(() => {
          const view = document.querySelector(".transcript");

          return view === null || view.scrollHeight - view.scrollTop - view.clientHeight > 2;
        }),
        longTasks: await longTasksSince(page, startedAt),
      };
    },
    { wide: WIDE, beforeGoto: delaySummary },
  );
}

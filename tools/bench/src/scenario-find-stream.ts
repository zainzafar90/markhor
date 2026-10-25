import type { Browser } from "playwright";

import { conversationStatuses, createConversation, sendText } from "./bench-api.ts";
import { withClient } from "./bench-browser.ts";
import type { ZenroServer } from "./bench-server.ts";
import { sleep, waitUntil } from "./bench-stats.ts";
import { openChatInPage } from "./page-actions.ts";
import type { LongTask } from "./page-probe.ts";
import { watchStripInPage } from "./page-strip.ts";
import { typeQuery } from "./scenario-find.ts";
import { WIDE } from "./scenario-strip.ts";

const IDLE_TIMEOUT_MS = 60_000;
/* the stream's prompt is a new turn; its mark lands first */
const MARK_SETTLE_MS = 2_000;
/* a word the fake stream repeats */
const STREAMED_WORD = "queue";

export type FindStreamResult = {
  seconds: number;
  paintMs: number[];
  stripRenders: number;
  /* renders that changed no mark: per-token work */
  stripIdleRenders: number;
  totalBefore: number;
  totalAfter: number;
  leftBottom: boolean;
  longTasks: LongTask[];
};

async function idle(server: ZenroServer, id: string): Promise<void> {
  await waitUntil(
    async () => (await conversationStatuses(server)).get(id) === "idle",
    IDLE_TIMEOUT_MS,
    "the chat to go idle",
  );
}

function total(text: string | null): number {
  return Number((text ?? "").split("/")[1] ?? Number.NaN);
}

/* S13/S14 under S3: find open, strip shown, a matching stream */
export async function runFindStream(
  browser: Browser,
  server: ZenroServer,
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
      await page.evaluate(() => window.zenroBench?.reset());

      await page.evaluate(watchStripInPage);

      const startedAt = await page.evaluate(() => performance.now());

      await idle(server, id);

      const watch = await page.evaluate(() => window.zenroStripWatch);
      const renders = watch?.renders ?? Number.NaN;

      return {
        seconds,
        paintMs: await page.evaluate(() => window.zenroBench?.paintMs.slice() ?? []),
        stripRenders: renders,
        stripIdleRenders: Math.max(0, renders - (watch?.markChanges ?? 0)),
        totalBefore,
        totalAfter: total(await count.textContent()),
        leftBottom: await page.evaluate(() => {
          const view = document.querySelector(".transcript");

          return view === null || view.scrollHeight - view.scrollTop - view.clientHeight > 2;
        }),
        longTasks: await page.evaluate(
          (from) => (window.zenroBench?.longTasks ?? []).filter((task) => task.start >= from),
          startedAt,
        ),
      };
    },
    { wide: WIDE },
  );
}

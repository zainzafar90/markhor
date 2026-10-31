import type { Browser, Page } from "playwright";

import { withClient, type WideLayout } from "./bench-browser.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { repeat } from "./bench-stats.ts";
import { toggleBookmarkInPage } from "./page-row.ts";
import {
  clickMarkInPage,
  installStripProbe,
  stripShapeInPage,
  type StripShape,
} from "./page-strip.ts";

const PAINT_TIMEOUT_MS = 15_000;
/* the transcript's focus highlight lasts 2.4 s */
const FOCUS_CLEAR_MS = 5_000;
const WHEEL_STEPS = 80;
const WHEEL_PX = 250;
const WHEEL_SETTLE_MS = 50;

export const WIDE: WideLayout = { viewport: { width: 1440, height: 900 } };

export type StripResult = {
  firstPaintMs: number[];
  shape: StripShape;
  heapWithBytes: number;
  heapWithoutBytes: number;
  loadedClickMs: number[];
  unloadedClickMs: number[];
  /* S21: bookmark click → strip mark painted */
  bookmarkMs: number[];
};

async function stripPaint(page: Page): Promise<number> {
  await page.waitForFunction(() => window.markhorStrip?.stripAt !== undefined, null, {
    timeout: PAINT_TIMEOUT_MS,
  });

  const seen = await page.evaluate(() => window.markhorStrip);

  return (seen?.stripAt ?? Number.NaN) - (seen?.readyAt ?? Number.NaN);
}

/* the menu closes on an off-screen anchor; a reply can push the prompt above the fold */
async function showNewestPrompt(page: Page): Promise<void> {
  const row = page.locator(".message-row").last();
  const box = await page.locator(".transcript").boundingBox();

  if (box === null) {
    throw new Error("no transcript to scroll");
  }

  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);

  for (let step = 0; step < WHEEL_STEPS; step += 1) {
    const inView = await row.evaluate((element) => {
      const top = element.getBoundingClientRect().top;
      const frame = element.closest(".transcript")?.getBoundingClientRect();

      return frame !== undefined && top > frame.top && top < frame.bottom - 80;
    });

    if (inView) {
      return;
    }

    await page.mouse.wheel(0, -WHEEL_PX);
    await page.waitForTimeout(WHEEL_SETTLE_MS);
  }

  throw new Error("the newest prompt never came on screen");
}

async function click(page: Page, index: number): Promise<{ ms: number; loaded: boolean }> {
  await page.waitForFunction(() => !document.querySelector(".transcript-row[data-focused]"), null, {
    timeout: FOCUS_CLEAR_MS,
  });

  return page.evaluate(clickMarkInPage, index);
}

/* S14: first paint, shape, heap, click to turn */
export async function runStrip(
  browser: Browser,
  server: MarkhorServer,
  conversationId: string,
  runs: number,
): Promise<StripResult> {
  return withClient(
    browser,
    server,
    conversationId,
    async (client) => {
      const { page } = client;

      await page.context().addInitScript(installStripProbe);

      const firstPaintMs = await repeat(runs, async () => {
        await page.reload();

        return stripPaint(page);
      });

      const shape = await page.evaluate(stripShapeInPage);
      const heapWithBytes = await client.memoryBytes();
      const loadedClickMs: number[] = [];
      const unloadedClickMs: number[] = [];

      for (let run = 0; run < runs; run += 1) {
        const index = Math.floor((shape.marks * run) / runs);

        for (const sample of [await click(page, index), await click(page, index)]) {
          (sample.loaded ? loadedClickMs : unloadedClickMs).push(sample.ms);
        }
      }

      /* S21: the newest prompt is mounted; mark it, then clear it */
      await page.reload();
      await page.locator('.transcript[data-phase="ready"] .message-row').last().waitFor();
      /* a mark made while the first turns read is in flight is lost */
      await page.locator(".timeline-mark").first().waitFor();
      await showNewestPrompt(page);

      const bookmarkMs: number[] = [];

      for (let run = 0; run < runs; run += 1) {
        bookmarkMs.push(await page.evaluate(toggleBookmarkInPage, true));
        await page.evaluate(toggleBookmarkInPage, false);
      }

      await page.evaluate(() => window.localStorage.setItem("markhor.timeline.hidden", "1"));
      await page.reload();
      await page.locator('.transcript[data-phase="ready"] .transcript-row').first().waitFor();

      return {
        firstPaintMs,
        shape,
        heapWithBytes,
        heapWithoutBytes: await client.memoryBytes(),
        loadedClickMs,
        unloadedClickMs,
        bookmarkMs,
      };
    },
    { wide: WIDE },
  );
}

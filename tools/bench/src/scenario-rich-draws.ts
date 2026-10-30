import type { Browser, Page } from "playwright";

import { createConversation, sendText, waitIdle } from "./bench-api.ts";
import { longTasksSince, withClient } from "./bench-browser.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { sleep } from "./bench-stats.ts";
import { loadOlderInPage, openChatInPage, scrollUpInPage } from "./page-actions.ts";
import { readDiagramRenders, scrollThroughDiagrams, watchRichBlocks } from "./page-rich-replies.ts";
import {
  diagramPrompt,
  flowchartSource,
  mermaidFence,
  SHORT_FILLER,
} from "./scenario-rich-content.ts";
import type { DrawResult, ScrollResult, StreamResult } from "./scenario-rich-types.ts";

const IDLE_TIMEOUT_MS = 240_000;
const NODES = 100;
const STEP_SETTLE_MS = 300;
const STEP_MAX_MS = 8_000;
const STREAM_SECONDS = 5;
const DIAGRAM_CHAT_REPLIES = 50;
const SMALL_NODES = 6;

export async function drawRuns(
  browser: Browser,
  live: MarkhorServer,
  samples: number,
): Promise<DrawResult> {
  const home = await createConversation(live, "Rich home");
  const chat = await createConversation(live, "Rich draws");

  for (let seed = 0; seed <= samples; seed += 1) {
    await sendText(live, chat, diagramPrompt(flowchartSource(NODES, seed)));
  }

  await waitIdle(live, [chat], IDLE_TIMEOUT_MS, "the diagram replies");

  return withClient(browser, live, home, async ({ page }) => {
    await page.evaluate(watchRichBlocks, 0);

    const mark = await page.evaluate(() => performance.now());

    await page.evaluate(openChatInPage, { conversationId: chat, click: true });

    const run = await page.evaluate(scrollThroughDiagrams, {
      settleMs: STEP_SETTLE_MS,
      maxStepMs: STEP_MAX_MS,
    });
    const [coldMs = Number.NaN, ...warmMs] = run.durations;

    return {
      coldMs,
      warmMs,
      failed: run.failed,
      stuck: run.stuck,
      reasons: run.reasons,
      longTasks: await longTasksSince(page, mark),
    };
  });
}

export async function streamRuns(browser: Browser, live: MarkhorServer): Promise<StreamResult> {
  const chat = await createConversation(live, "Rich stream");

  await sendText(live, chat, `diagram\n\n${mermaidFence(flowchartSource(SMALL_NODES, 0))}`);
  await waitIdle(live, [chat], IDLE_TIMEOUT_MS, "the diagram reply");

  return withClient(browser, live, chat, async ({ page }) => {
    const figure = page.locator('figure[data-diagram="drawn"]').first();

    await figure.waitFor({ timeout: STEP_MAX_MS });
    await sendText(live, chat, `stream [fake:stream=${STREAM_SECONDS}@100]`);
    await page.locator(".transcript").evaluate((element) => element.scrollTo(0, 0));
    await sleep(500);

    const [before = Number.NaN] = await page.evaluate(readDiagramRenders);

    await sleep((STREAM_SECONDS + 1) * 1_000);
    await waitIdle(live, [chat], IDLE_TIMEOUT_MS, "the streamed reply");

    const [after = Number.NaN] = await page.evaluate(readDiagramRenders);

    return { rendersBefore: before, rendersAfter: after, seconds: STREAM_SECONDS };
  });
}

async function loadAllHistory(page: Page): Promise<void> {
  let loaded = 0;

  for (let attempt = 0; attempt < 10; attempt += 1) {
    const next = await page.evaluate(loadOlderInPage, 15_000);

    if (next === loaded) {
      return;
    }

    loaded = next;
  }
}

export async function scrollRuns(
  browser: Browser,
  live: MarkhorServer,
  seconds: number,
): Promise<ScrollResult> {
  const home = await createConversation(live, "Rich scroll home");
  const chat = await createConversation(live, "Rich scroll");

  for (let seed = 0; seed < DIAGRAM_CHAT_REPLIES; seed += 1) {
    await sendText(live, chat, diagramPrompt(flowchartSource(SMALL_NODES, seed), SHORT_FILLER));
  }

  await waitIdle(live, [chat], IDLE_TIMEOUT_MS, "the fifty diagram replies");

  return withClient(browser, live, home, async ({ page }) => {
    await page.evaluate(openChatInPage, { conversationId: chat, click: true });
    await loadAllHistory(page);
    await page.evaluate(watchRichBlocks, 0);
    await page.evaluate(scrollThroughDiagrams, {
      settleMs: STEP_SETTLE_MS,
      maxStepMs: STEP_MAX_MS,
    });

    const run = await page.evaluate(scrollUpInPage, { seconds, stopPx: 1_000 });
    const longTasks = await longTasksSince(page, run.startedAt);
    const elapsed = (run.endedAt - run.startedAt) / 1_000;

    return {
      diagrams: DIAGRAM_CHAT_REPLIES,
      fps: run.frames / elapsed,
      longTasks: longTasks.filter((task) => task.start <= run.endedAt),
    };
  });
}

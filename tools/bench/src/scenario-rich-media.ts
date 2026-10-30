import type { Browser, Page } from "playwright";

import { createConversation, sendText, waitIdle } from "./bench-api.ts";
import { longTasksSince, withClient } from "./bench-browser.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { sleep } from "./bench-stats.ts";
import { openChatInPage } from "./page-actions.ts";
import {
  countChips,
  readFormulaTimes,
  scrollThroughDiagrams,
  watchRichBlocks,
} from "./page-rich-replies.ts";
import { formulaPrompt, REMOTE_HOST, remoteImagePrompt } from "./scenario-rich-content.ts";
import type { FormulaResult, NetworkResult } from "./scenario-rich-types.ts";

const IDLE_TIMEOUT_MS = 240_000;
const FORMULAS = 200;
const FORMULA_TIMEOUT_MS = 20_000;
const IMAGE_REPLIES = 10;
const IMAGES_PER_REPLY = 100;

async function oneFormulaChat(
  page: Page,
  chat: string,
): Promise<{ ms: number; tasks: Awaited<ReturnType<typeof longTasksSince>> }> {
  await page.evaluate(watchRichBlocks, FORMULAS);

  const mark = await page.evaluate(() => performance.now());

  await page.evaluate(openChatInPage, { conversationId: chat, click: true });
  await page.waitForFunction(() => window.markhorRich?.formulas.finished != null, null, {
    timeout: FORMULA_TIMEOUT_MS,
  });

  const times = await page.evaluate(readFormulaTimes);

  if (times?.started == null || times.finished == null) {
    throw new Error(`formulas drew ${times?.found ?? 0} of ${FORMULAS}`);
  }

  return { ms: times.finished - times.started, tasks: await longTasksSince(page, mark) };
}

export async function formulaRuns(browser: Browser, live: MarkhorServer): Promise<FormulaResult> {
  const home = await createConversation(live, "Math home");
  const cold = await createConversation(live, "Math cold");
  const warm = await createConversation(live, "Math warm");

  await sendText(live, cold, formulaPrompt(FORMULAS, 1));
  await sendText(live, warm, formulaPrompt(FORMULAS, 2));
  await waitIdle(live, [cold, warm], IDLE_TIMEOUT_MS, "the formula replies");

  return withClient(browser, live, home, async ({ page }) => {
    const first = await oneFormulaChat(page, cold);
    const second = await oneFormulaChat(page, warm);

    return {
      count: FORMULAS,
      coldMs: first.ms,
      warmMs: second.ms,
      longTasks: second.tasks,
    };
  });
}

export async function networkRuns(browser: Browser, live: MarkhorServer): Promise<NetworkResult> {
  const home = await createConversation(live, "Images home");
  const chat = await createConversation(live, "Images");

  for (let round = 0; round < IMAGE_REPLIES; round += 1) {
    await sendText(live, chat, remoteImagePrompt(IMAGES_PER_REPLY, round));
  }

  await waitIdle(live, [chat], IDLE_TIMEOUT_MS, "the image replies");

  return withClient(browser, live, home, async ({ page }) => {
    const other: string[] = [];
    const origin = new URL(page.url()).origin;

    await page.route(`https://${REMOTE_HOST}/**`, (route) => route.abort());
    page.on("request", (request) => {
      const url = request.url();

      if (!url.startsWith(origin) && !url.startsWith("blob:") && !url.startsWith("data:")) {
        other.push(url);
      }
    });
    await page.evaluate(watchRichBlocks, 0);
    await page.evaluate(openChatInPage, { conversationId: chat, click: true });
    await page.evaluate(scrollThroughDiagrams, { settleMs: 200, maxStepMs: 4_000 });

    const chips = await page.evaluate(countChips);
    const beforeTap = other.length;

    await page.locator(".rich-image-chip").first().click();
    await sleep(500);

    return {
      images: IMAGE_REPLIES * IMAGES_PER_REPLY,
      chips,
      beforeTap,
      afterTap: other.length,
    };
  });
}

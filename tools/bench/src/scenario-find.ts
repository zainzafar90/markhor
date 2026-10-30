import type { Page } from "playwright";

import { longTasksSince, type BenchClient } from "./bench-browser.ts";
import { openChatInPage } from "./page-actions.ts";
import { pageShortcut } from "./bench-shortcut-key.ts";
import { armCountInPage, armStepInPage } from "./page-find.ts";
import type { LongTask } from "./page-probe.ts";

const STEP_TIMEOUT_MS = 15_000;
/* a user's pace; above the app's debounce */
const TYPE_DELAY_MS = 90;
/* about 5,000 hits, the spec's size, in any seed */
const COUNT_QUERY = "turn 2";
/* three letters in most replies: about 22,000 hits */
const STRESS_QUERY = "seq";
/* dense in every reply, for painting while scrolling */
export const HIGHLIGHT_QUERY = "queue";
/* one 5-digit prompt each, 1,402 blocks apart: each step loads */
function oldTurn(run: number): string {
  return `turn ${10_000 + ((run * 701) % 14_000)}`;
}

export type FindResult = {
  countMs: number[];
  /* typing stops → loaded-rows count painted; NaN when none showed */
  partialMs: number[];
  stressCountMs: number[];
  firstReplyBytes: number;
  total: string;
  stressTotal: string;
  loadedStepMs: number[];
  unloadedStepMs: number[];
  /* old-match steps that needed no page load */
  oldStepsLoaded: number;
  maxTouched: number;
  stepLongTasks: LongTask[];
};

async function openFind(page: Page): Promise<void> {
  await page.keyboard.press("Escape");

  /* desktop keeps find in the header overflow */
  if (await page.locator("#chat-find-button").isVisible()) {
    await page.locator("#chat-find-button").click();
  } else {
    await page.keyboard.press(await pageShortcut(page, "f"));
  }

  await page.locator("#chat-find-input").waitFor();
}

export async function typeQuery(client: BenchClient, query: string): Promise<[number, number]> {
  const { page } = client;
  const from = Date.now();

  await openFind(page);
  await page.evaluate(armCountInPage, query);
  await page.locator("#chat-find-input").pressSequentially(query, { delay: TYPE_DELAY_MS });
  await page.waitForFunction(() => window.markhorFind?.countMs != null, null, {
    timeout: STEP_TIMEOUT_MS,
  });

  const ms = await page.evaluate(() => window.markhorFind?.countMs ?? Number.NaN);

  return [
    ms,
    client.meter.bytesFor(`/find?${new URLSearchParams({ q: query })}`, from, Date.now()),
  ];
}

async function countText(page: Page): Promise<string> {
  return (await page.locator(".find-count [aria-hidden]").textContent()) ?? "";
}

async function step(
  page: Page,
  key: string,
): Promise<{ ms: number; loaded: boolean; touched: number }> {
  await page.evaluate(armStepInPage);
  await page.keyboard.press(key);
  await page.waitForFunction(() => window.markhorFind?.stepMs != null, null, {
    timeout: STEP_TIMEOUT_MS,
  });

  return page.evaluate(() => ({
    ms: window.markhorFind?.stepMs ?? Number.NaN,
    loaded: window.markhorFind?.stepLoaded ?? false,
    touched: window.markhorFind?.touched ?? Number.NaN,
  }));
}

/* S13: count latency, then Enter on loaded and unloaded matches */
export async function runFind(
  client: BenchClient,
  conversationId: string,
  samples: number,
): Promise<FindResult> {
  const { page } = client;
  const result: FindResult = {
    countMs: [],
    partialMs: [],
    stressCountMs: [],
    firstReplyBytes: 0,
    total: "",
    stressTotal: "",
    loadedStepMs: [],
    unloadedStepMs: [],
    oldStepsLoaded: 0,
    maxTouched: 0,
    stepLongTasks: [],
  };

  await page.evaluate(openChatInPage, { conversationId, click: true });

  for (let run = 0; run < samples; run += 1) {
    result.stressCountMs.push((await typeQuery(client, STRESS_QUERY))[0]);
  }

  result.stressTotal = await countText(page);

  for (let run = 0; run < samples; run += 1) {
    const [ms, bytes] = await typeQuery(client, COUNT_QUERY);

    result.countMs.push(ms);
    result.partialMs.push(await page.evaluate(() => window.markhorFind?.partialMs ?? Number.NaN));
    result.firstReplyBytes = Math.max(result.firstReplyBytes, bytes);
  }

  result.total = await countText(page);
  await page.keyboard.press("Enter");

  const startedAt = await page.evaluate(() => performance.now());

  /* 50 in the full run, as the spec measures */
  for (let run = 0; run < (samples * 5) / 2; run += 1) {
    const done = await step(page, "Enter");

    result.maxTouched = Math.max(result.maxTouched, done.touched);
    (done.loaded ? result.loadedStepMs : result.unloadedStepMs).push(done.ms);
  }

  result.stepLongTasks = await longTasksSince(page, startedAt);
  for (let run = 0; run < samples; run += 1) {
    await typeQuery(client, oldTurn(run));

    const done = await step(page, "Enter");

    result.oldStepsLoaded += done.loaded ? 1 : 0;
    (done.loaded ? result.loadedStepMs : result.unloadedStepMs).push(done.ms);
  }

  await page.keyboard.press("Escape");

  return result;
}

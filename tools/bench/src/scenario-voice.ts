import type { Browser, Page } from "playwright";

import { createConversation, sendText, waitIdle } from "./bench-api.ts";
import { withClient } from "./bench-browser.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { sleep } from "./bench-stats.ts";
import { installFakeVoice } from "./page-voice.ts";
import type { DeriveResult } from "./scenario-voice-derive.ts";

const IDLE = 'button[aria-label="Read this reply aloud"]';
const PAUSE = 'button[aria-label="Pause reading"]';
const IDLE_WATCH_MS = 1_500;
const TURN_TIMEOUT_MS = 60_000;
const END_STEPS = 600;

export type VoiceResult = {
  derive: DeriveResult;
  firstWordMs: number[];
  idle: { speaks: number; listeners: number };
  pieces: string[];
  escapeStopped: boolean;
  finishedCleanly: boolean;
};

export type PageVoice = Omit<VoiceResult, "derive">;

function speaksNow(page: Page): Promise<number> {
  return page.evaluate(() => window.markhorVoice?.speaks.length ?? 0);
}

async function tapRead(page: Page): Promise<number> {
  const before = await speaksNow(page);

  await page.locator(IDLE).last().click();
  await page.waitForFunction((count) => (window.markhorVoice?.speaks.length ?? 0) > count, before);

  return before;
}

async function firstWord(page: Page): Promise<number> {
  const before = await tapRead(page);

  return page.evaluate((index) => {
    const spoke = window.markhorVoice?.speaks[index];
    const tapped = window.markhorTapAt;

    if (spoke === undefined || tapped === undefined) {
      throw new Error("the fake voice or the tap time is missing");
    }

    return spoke.at - tapped;
  }, before);
}

/* Escape must reach the app's voice and bring the button back */
async function escapeStops(page: Page): Promise<boolean> {
  const stopsBefore = await page.evaluate(() => window.markhorVoice?.stops() ?? 0);

  await page.keyboard.press("Escape");
  await page.waitForFunction((count) => (window.markhorVoice?.stops() ?? 0) > count, stopsBefore);
  await page.locator(IDLE).last().waitFor();

  return (await page.locator(PAUSE).count()) === 0;
}

/* the app reports each piece done until the reply ends */
async function readThrough(page: Page): Promise<{ pieces: string[]; ended: boolean }> {
  const from = await tapRead(page);

  for (let step = 0; step < END_STEPS; step += 1) {
    if ((await page.locator(PAUSE).count()) === 0) {
      const spoken = await page.evaluate(
        (start) => (window.markhorVoice?.speaks ?? []).slice(start).map((speak) => speak.text),
        from,
      );

      return { pieces: spoken, ended: true };
    }

    await page.evaluate(() => window.markhorVoice?.end());
  }

  return { pieces: [], ended: false };
}

async function measure(page: Page, reads: number): Promise<PageVoice> {
  await page.locator(IDLE).last().waitFor();
  await sleep(IDLE_WATCH_MS);

  const idle = await page.evaluate(() => ({
    speaks: window.markhorVoice?.speaks.length ?? 0,
    listeners: window.markhorVoice?.listeners() ?? 0,
  }));
  const firstWordMs: number[] = [];

  for (let read = 0; read < reads; read += 1) {
    firstWordMs.push(await firstWord(page));
    await escapeStops(page);
  }

  const { pieces, ended } = await readThrough(page);

  await tapRead(page);

  return {
    firstWordMs,
    idle,
    pieces,
    escapeStopped: await escapeStops(page),
    finishedCleanly: ended,
  };
}

/* S44 page side: one real fake-agent turn, the app's voice faked, nothing audible */
export async function runVoice(
  browser: Browser,
  live: MarkhorServer,
  reads: number,
): Promise<PageVoice> {
  const chat = await createConversation(live, "Voice");

  await sendText(live, chat, "Read this back to me");
  await waitIdle(live, [chat], TURN_TIMEOUT_MS, "the turn to end");

  return withClient(browser, live, chat, ({ page }) => measure(page, reads), {
    beforeGoto: (page) => void page.addInitScript(installFakeVoice),
  });
}

import type { Page } from "playwright";

import { sleep } from "./bench-stats.ts";

export const BUTTON = '[data-testid="voice-mode-button"]';
export const BAR = '[data-testid="voice-mode-bar"]';
export const WORDS = "list the source files";
const STEP_LIMIT = 400;

export type Posts = { at: number; body: string }[];

export function listenForPosts(page: Page): Posts {
  const posts: Posts = [];

  page.on("request", (request) => {
    if (request.method() === "POST" && request.url().includes("/commands")) {
      posts.push({ at: Date.now(), body: request.postData() ?? "" });
    }
  });

  return posts;
}

export type VoiceCounts = {
  starts: number;
  stops: number;
  cancels: number;
  speaks: number;
  turns: number;
};

export const counts = (page: Page): Promise<VoiceCounts> =>
  page.evaluate(() => {
    const fake = window.markhorVoiceMode;

    if (!fake) {
      throw new Error("no fake voice mode installed");
    }

    return { ...fake.calls, speaks: fake.speaks.length, turns: fake.turnEnds.length };
  });

export async function until(page: Page, what: string, test: () => Promise<boolean>): Promise<void> {
  for (let step = 0; step < STEP_LIMIT; step += 1) {
    if (await test()) {
      return;
    }

    await sleep(50);
  }

  const bar = await page
    .locator(BAR)
    .innerText()
    .catch(() => "no bar");

  throw new Error(`voice mode bench: ${what} never happened (bar: ${bar})`);
}

export const phaseIs = (page: Page, phase: string) => async (): Promise<boolean> =>
  (await page.locator(`${BAR}[data-phase="${phase}"]`).count()) > 0;

export const emitWords = (page: Page, text: string): Promise<void> =>
  page.evaluate((words) => window.markhorVoiceMode?.emit({ kind: "partial", text: words }), text);

import type { Browser, Page } from "playwright";

import { createConversation } from "./bench-api.ts";
import { longTasksSince, withClient } from "./bench-browser.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { repeat, sleep } from "./bench-stats.ts";
import {
  installFakeSpeech,
  listeningPainted,
  streamPartials,
  wordsPainted,
} from "./page-dictation.ts";
import type { KeyPaint, LongTask } from "./page-probe.ts";
import { timeKey } from "./scenario-composer.ts";

const MIC = '[data-testid="dictation-mic"]';
const STRIP = '[data-testid="dictation-strip"]';
const BOX = ".composer-input";
const PARTIALS_PER_SECOND = 50;
/* past the 300 ms tap line, so release stops the take */
const HOLD_MS = 350;
const IDLE_WATCH_MS = 1_500;
/* about 10 s of speech */
const SPEECH = "add a regression test for the empty draft case and then run the whole suite again ";
const TYPED = "refactor the queue so retries keep their command id ";

export type Idle = { starts: number; languages: number; listeners: number; ticks: number };

export type DictationResult = {
  pressToListening: number[];
  releaseToText: number[];
  partials: { changes: number; sent: number; windowMs: number };
  longTasks: LongTask[];
  keys: KeyPaint[];
  idleBefore: Idle;
  idleAfter: Idle;
  draftKept: boolean;
};

async function readIdle(page: Page): Promise<Idle> {
  return page.evaluate(() => {
    const speech = window.markhorSpeech;

    if (!speech) {
      throw new Error("no fake speech installed");
    }

    return { starts: speech.calls.starts, languages: speech.calls.languages, ...speech.alive() };
  });
}

function emit(page: Page, event: object): Promise<void> {
  return page.evaluate((payload) => window.markhorSpeech?.emit(payload), event);
}

async function micCenter(page: Page): Promise<{ x: number; y: number }> {
  const box = await page.locator(MIC).boundingBox();

  if (box === null) {
    throw new Error("the mic button has no box");
  }

  return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
}

/* hold the mic, say ten seconds' worth, let go */
async function holdTake(page: Page, run: number): Promise<{ press: number; release: number }> {
  const at = await micCenter(page);
  const text = `${SPEECH}${run}`;

  await page.mouse.move(at.x, at.y);
  await page.mouse.down();

  const press = await page.evaluate(listeningPainted);

  await emit(page, { kind: "partial", text });
  await sleep(HOLD_MS);
  await page.mouse.up();

  const release = await page.evaluate(wordsPainted, text);

  await page.fill(BOX, "");
  return { press, release };
}

/* tap to start, 50 partials a second, tap to stop */
async function partialStream(page: Page, seconds: number) {
  await page.click(MIC);
  await page.locator(`${STRIP}[data-phase="listening"]`).waitFor();

  const from = await page.evaluate(() => performance.now());
  const partials = await page.evaluate(streamPartials, {
    perSecond: PARTIALS_PER_SECOND,
    seconds,
  });
  const longTasks = await longTasksSince(page, from);

  await page.click(MIC);
  await page.locator(STRIP).waitFor({ state: "detached" });
  await page.fill(BOX, "");
  return { partials, longTasks };
}

/* typed on during a tap-started take: the words still land, at the end */
async function draftChangedMidTake(page: Page): Promise<boolean> {
  await page.fill(BOX, "fix");
  await page.click(MIC);
  await page.locator(`${STRIP}[data-phase="listening"]`).waitFor();
  await page.click(BOX);
  await page.keyboard.press("End");
  await page.keyboard.type(" the bug");
  await emit(page, { kind: "partial", text: "please" });
  await page.click(MIC);
  await page.locator(".dictation-notice").waitFor();

  const value = await page.inputValue(BOX);
  const note = (await page.locator(".dictation-notice").textContent()) ?? "";

  await page.fill(BOX, "");
  return value === "fix the bug please" && note.includes("Added at the end");
}

async function typeWithMic(page: Page, keystrokes: number): Promise<KeyPaint[]> {
  const chars = [...TYPED.repeat(Math.ceil(keystrokes / TYPED.length))].slice(0, keystrokes);

  await page.click(BOX);
  return repeat(chars.length, () =>
    timeKey(page, { wait: { kind: "render" }, endsOn: "input" }, () =>
      page.keyboard.type(chars.shift() ?? " "),
    ),
  );
}

function fakeShell(page: Page): void {
  void page.addInitScript(installFakeSpeech);
}

/* S27: the page side of dictation; the native recogniser is the manual half */
export async function runDictation(
  browser: Browser,
  live: MarkhorServer,
  sizes: { takes: number; seconds: number; keystrokes: number },
): Promise<DictationResult> {
  const chat = await createConversation(live, "Dictation");

  return withClient(
    browser,
    live,
    chat,
    async ({ page }) => {
      await page.locator(MIC).waitFor();
      await sleep(IDLE_WATCH_MS);

      const idleBefore = await readIdle(page);
      const takes = await repeat(sizes.takes, (run) => holdTake(page, run));
      const { partials, longTasks } = await partialStream(page, sizes.seconds);
      const keys = await typeWithMic(page, sizes.keystrokes);

      await page.fill(BOX, "");

      const draftKept = await draftChangedMidTake(page);

      return {
        pressToListening: takes.map((take) => take.press),
        releaseToText: takes.map((take) => take.release),
        partials,
        longTasks,
        keys,
        idleBefore,
        idleAfter: await readIdle(page),
        draftKept,
      };
    },
    { beforeGoto: fakeShell },
  );
}

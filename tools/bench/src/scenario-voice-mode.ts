import type { Browser, Page } from "playwright";

import { createConversation, sendText, waitIdle } from "./bench-api.ts";
import { withClient } from "./bench-browser.ts";
import type { ZenroServer } from "./bench-server.ts";
import { sleep } from "./bench-stats.ts";
import { installFakeVoiceMode } from "./page-voice-mode.ts";

const BUTTON = '[data-testid="voice-mode-button"]';
const BAR = '[data-testid="voice-mode-bar"]';
const WORDS = "list the source files";
const WINDOW_MS = 2_000;
const SETTLE_MS = 1_500;
const TURN_TIMEOUT_MS = 60_000;
const KEEP_TALKING_MS = 3_000;
const STEP_LIMIT = 400;

export type VoiceModeResult = {
  /* ms past the end of the 2 s window until the message was posted */
  sendAfterWindowMs: number[];
  /* ms from a reply showing as finished to the first spoken word */
  firstWordMs: number[];
  idle: { starts: number; speaks: number; listeners: number };
  /* the mic opened again after each reply was read */
  loopClosed: boolean;
  /* a take that keeps changing posted nothing */
  talkingNotSent: boolean;
  escapeClosedMic: boolean;
  hiddenClosedMic: boolean;
};

type Posts = { at: number; body: string }[];

function listenForPosts(page: Page): Posts {
  const posts: Posts = [];

  page.on("request", (request) => {
    if (request.method() === "POST" && request.url().includes("/commands")) {
      posts.push({ at: Date.now(), body: request.postData() ?? "" });
    }
  });

  return posts;
}

const counts = (page: Page) =>
  page.evaluate(() => {
    const fake = window.zenroVoiceMode;

    if (!fake) {
      throw new Error("no fake voice mode installed");
    }

    return { ...fake.calls, speaks: fake.speaks.length, turns: fake.turnEnds.length };
  });

async function until(page: Page, what: string, test: () => Promise<boolean>): Promise<void> {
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

const phaseIs = (page: Page, phase: string) => async () =>
  (await page.locator(`${BAR}[data-phase="${phase}"]`).count()) > 0;

const emitWords = (page: Page, text: string) =>
  page.evaluate((words) => window.zenroVoiceMode?.emit({ kind: "partial", text: words }), text);

/* the reply is read piece by piece, then the mic opens again */
async function readThrough(page: Page, startsBefore: number): Promise<void> {
  await until(page, "the reply to be read and the mic to reopen", async () => {
    await page.evaluate(() => window.zenroVoiceMode?.endSpeech());

    return (await counts(page)).starts > startsBefore;
  });
}

async function oneLoop(page: Page, posts: Posts, first: boolean): Promise<[number, number]> {
  const before = await counts(page);
  const postsBefore = posts.length;

  if (first) {
    await page.locator(BUTTON).click();
  }

  await until(page, "listening", phaseIs(page, "listening"));
  await emitWords(page, WORDS);
  await until(page, "the take to end", async () => (await counts(page)).stops > before.stops);

  const stoppedAt = await page.evaluate(() => window.zenroVoiceMode?.stoppedAt.at(-1) ?? 0);

  await until(page, "the message to post", async () => posts.length > postsBefore);

  const sentAt = posts[postsBefore]?.at ?? 0;

  await until(page, "the reply to finish", async () => (await counts(page)).turns > before.turns);
  await until(page, "the first word", async () => (await counts(page)).speaks > before.speaks);

  const firstWord = await page.evaluate(
    ({ turn, speak }) => {
      const fake = window.zenroVoiceMode;
      const ended = fake?.turnEnds[turn];
      const spoke = fake?.speaks[speak]?.at;

      if (ended === undefined || spoke === undefined) {
        throw new Error("the fake voice or the reply end time is missing");
      }

      return spoke - ended;
    },
    { turn: before.turns, speak: before.speaks },
  );

  await readThrough(page, before.starts);

  return [Math.max(0, sentAt - (stoppedAt + WINDOW_MS)), firstWord];
}

/* words that keep arriving are never an end of speech */
async function talkingNotSent(page: Page, posts: Posts): Promise<boolean> {
  const before = posts.length;
  const startedAt = Date.now();
  let word = 0;

  await until(page, "listening", phaseIs(page, "listening"));

  while (Date.now() - startedAt < KEEP_TALKING_MS) {
    word += 1;
    await emitWords(page, `${WORDS} and ${"more ".repeat(word)}`);
    await sleep(300);
  }

  return posts.length === before && (await phaseIs(page, "listening")());
}

async function micClosed(page: Page, cancelsBefore: number): Promise<boolean> {
  await until(
    page,
    "the mic to be cancelled",
    async () => (await counts(page)).cancels > cancelsBefore,
  );
  await until(page, "voice mode to end", async () => {
    const bar = page.locator(BAR);

    return (await bar.count()) === 0 || (await bar.getAttribute("data-phase")) === "off";
  });

  const listeners = await page.evaluate(() => window.zenroVoiceMode?.listeners());

  return listeners?.recognizer === 0;
}

async function measure(page: Page, loops: number): Promise<VoiceModeResult> {
  const posts = listenForPosts(page);

  await page.locator(BUTTON).waitFor();
  await sleep(SETTLE_MS);

  const idleCounts = await counts(page);
  const idleListeners = await page.evaluate(() => window.zenroVoiceMode?.listeners());
  const idle = {
    starts: idleCounts.starts,
    speaks: idleCounts.speaks,
    listeners: (idleListeners?.recognizer ?? 1) + (idleListeners?.speech ?? 1),
  };
  const sendAfterWindowMs: number[] = [];
  const firstWordMs: number[] = [];

  for (let loop = 0; loop < loops; loop += 1) {
    const [sent, word] = await oneLoop(page, posts, loop === 0);

    sendAfterWindowMs.push(sent);
    firstWordMs.push(word);
  }

  const after = await counts(page);
  const noEarlySend = await talkingNotSent(page, posts);
  const cancelsBeforeEscape = (await counts(page)).cancels;

  await page.keyboard.press("Escape");

  const escapeClosedMic = await micClosed(page, cancelsBeforeEscape);

  await page.locator(BUTTON).click();
  await until(page, "listening", phaseIs(page, "listening"));

  const cancelsBeforeHide = (await counts(page)).cancels;

  await page.evaluate(() => window.zenroVoiceMode?.hide());

  return {
    sendAfterWindowMs,
    firstWordMs,
    idle,
    loopClosed: after.starts === loops + 1,
    talkingNotSent: noEarlySend,
    escapeClosedMic,
    hiddenClosedMic: await micClosed(page, cancelsBeforeHide),
  };
}

/* S44 voice mode, page side: a real fake-agent turn, the app's mic and voice faked */
export async function runVoiceMode(
  browser: Browser,
  live: ZenroServer,
  loops: number,
): Promise<VoiceModeResult> {
  const chat = await createConversation(live, "Voice mode");

  await sendText(live, chat, "Say something I can hear");
  await waitIdle(live, [chat], TURN_TIMEOUT_MS, "the first turn to end");

  return withClient(browser, live, chat, ({ page }) => measure(page, loops), {
    beforeGoto: (page) => void page.addInitScript(installFakeVoiceMode),
  });
}

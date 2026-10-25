import type { Browser, Page } from "playwright";

import { createConversation, liveRunId, sendText, steerRun, uuidV7 } from "./bench-api.ts";
import { openClient } from "./bench-browser.ts";
import { sampleRssKib, type ZenroServer } from "./bench-server.ts";
import { waitUntil } from "./bench-stats.ts";
import type { KeyPaint } from "./page-composer.ts";
import {
  armSteerClick,
  armSteerRow,
  installSteerProbe,
  steerClickResult,
  steerRowResult,
} from "./page-steer.ts";

const ACCEPT_SAMPLES = 30;
const RSS_AFTER_STEERS = 20;
const CLICK_SAMPLES = 20;
const DEVICE_SAMPLES = 20;
const RUN_TIMEOUT_MS = 15_000;
const BUTTON = '[data-testid="steer-button"]';

export type SteerResult = {
  acceptMs: number[];
  rssAfterSteersKib: number;
  clicks: KeyPaint[];
  /* steer acknowledged → painted on the other page */
  deviceAckMs: number[];
  /* steer POST sent → painted on the other page */
  deviceSendMs: number[];
};

type LiveTurn = { conversation: string; runId: string };

const epochNow = (): number => performance.timeOrigin + performance.now();

/* a fake turn that hangs until stopped */
async function liveTurn(server: ZenroServer, title: string): Promise<LiveTurn> {
  const conversation = await createConversation(server, title);
  const found: { runId: string | null } = { runId: null };

  await sendText(server, conversation, "Hold this turn open [fake:hang]");
  await waitUntil(
    async () => {
      found.runId = await liveRunId(server, conversation);
      return found.runId !== null;
    },
    RUN_TIMEOUT_MS,
    "the live run",
  );

  if (found.runId === null) {
    throw new Error(`no live run in ${conversation}`);
  }

  return { conversation, runId: found.runId };
}

async function timeAccepts(server: ZenroServer, turn: LiveTurn) {
  const acceptMs: number[] = [];
  let rssAfterSteersKib = Number.NaN;

  for (let index = 0; index < ACCEPT_SAMPLES; index += 1) {
    const started = performance.now();

    await steerRun(server, turn.conversation, turn.runId, `accept ${index}`);
    acceptMs.push(performance.now() - started);

    if (index + 1 === RSS_AFTER_STEERS) {
      rssAfterSteersKib = await sampleRssKib(server.pid);
    }
  }

  return { acceptMs, rssAfterSteersKib };
}

async function clickSteer(page: Page, text: string): Promise<KeyPaint> {
  await page.fill(".composer-input", text);
  await page.locator(`${BUTTON}:not([disabled])`).waitFor({ timeout: RUN_TIMEOUT_MS });
  await page.evaluate(armSteerClick, text);
  await page.click(BUTTON);

  const paint = await page.evaluate(steerClickResult);

  /* the box clears once the server stored it */
  await page.waitForFunction(
    () => document.querySelector<HTMLTextAreaElement>(".composer-input")?.value === "",
  );

  return paint;
}

async function timeClicks(page: Page): Promise<KeyPaint[]> {
  const clicks: KeyPaint[] = [];

  await page.evaluate(installSteerProbe);
  await page.locator(BUTTON).waitFor({ timeout: RUN_TIMEOUT_MS });

  for (let index = 0; index < CLICK_SAMPLES; index += 1) {
    clicks.push(await clickSteer(page, `click steer ${index} ${uuidV7()}`));
  }

  return clicks;
}

async function timeOtherDevice(server: ZenroServer, page: Page, turn: LiveTurn) {
  const deviceAckMs: number[] = [];
  const deviceSendMs: number[] = [];

  await page.evaluate(installSteerProbe);

  for (let index = 0; index < DEVICE_SAMPLES; index += 1) {
    const text = `device steer ${index} ${uuidV7()}`;

    await page.evaluate(armSteerRow, text);

    const sent = epochNow();

    await steerRun(server, turn.conversation, turn.runId, text);

    const acked = epochNow();
    const painted = await page.evaluate(steerRowResult);

    deviceAckMs.push(painted - acked);
    deviceSendMs.push(painted - sent);
  }

  return { deviceAckMs, deviceSendMs };
}

/* S9: accept, sender paint, second device, RSS */
export async function runSteer(browser: Browser, server: ZenroServer): Promise<SteerResult> {
  const accepted = await timeAccepts(server, await liveTurn(server, "Steer accept chat"));
  const turn = await liveTurn(server, "Steer paint chat");
  const sender = await openClient(browser, server, turn.conversation);

  try {
    const clicks = await timeClicks(sender.page);
    const other = await openClient(browser, server, turn.conversation);

    try {
      return { ...accepted, clicks, ...(await timeOtherDevice(server, other.page, turn)) };
    } finally {
      await other.close();
    }
  } finally {
    await sender.close();
  }
}

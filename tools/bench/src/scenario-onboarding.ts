import type { Browser, Page } from "playwright";

import {
  AGENT_ROW,
  MACHINE_SECTION,
  SETUP_DIALOG,
  SETUP_MODULE,
  WELCOME_TITLE,
  installFirstRunMarks,
  scanPaintMs,
  armScanClock,
  welcomePaintMs,
} from "./page-onboarding.ts";
import { installProbe, type LongTask } from "./page-probe.ts";
import { repeat } from "./bench-stats.ts";

const VIEWPORT = { width: 1280, height: 800 };
const WAIT_MS = 15_000;
const FINISH_KEYS = 12;

export type OnboardingResult = {
  /* shell mounted to Welcome painted: the first load, then reloads */
  welcomeColdMs: number;
  welcomeMs: number[];
  /* Get started to every machine's rows painted on Agents */
  scanMs: number[];
  machines: number;
  machinesWithRows: number;
  /* long tasks over the step changes of the scan runs */
  stepTasks: LongTask[];
  /* requests for the lazy setup module */
  setupRequestsExistingUser: number;
  setupRequestsAfterDone: number;
};

async function inFreshPage<T>(
  browser: Browser,
  use: (page: Page, requests: string[]) => Promise<T>,
  prepare: (page: Page) => Promise<void> = async () => undefined,
): Promise<T> {
  const context = await browser.newContext({ viewport: VIEWPORT });

  try {
    await context.addInitScript(installProbe);
    await context.addInitScript(installFirstRunMarks);

    const page = await context.newPage();
    const requests: string[] = [];

    page.on("request", (request) => requests.push(request.url()));
    await prepare(page);

    return await use(page, requests);
  } finally {
    await context.close();
  }
}

function setupRequests(requests: readonly string[]): number {
  return requests.filter((url) => url.includes(SETUP_MODULE)).length;
}

/* the first load fetches the lazy module by module; reloads show the warm path */
async function welcomeSamples(
  browser: Browser,
  origin: string,
  reloads: number,
): Promise<{ coldMs: number; warmMs: number[] }> {
  return inFreshPage(browser, async (page) => {
    await page.goto(`${origin}/?mock=1&seed=0`);
    await page.locator(WELCOME_TITLE).waitFor({ timeout: WAIT_MS });

    const coldMs = await page.evaluate(welcomePaintMs);
    const warmMs = await repeat(reloads, async () => {
      await page.reload();
      await page.locator(WELCOME_TITLE).waitFor({ timeout: WAIT_MS });

      return page.evaluate(welcomePaintMs);
    });

    return { coldMs, warmMs };
  });
}

async function scanSample(
  browser: Browser,
  origin: string,
): Promise<{ ms: number; machines: number; withRows: number; tasks: LongTask[] }> {
  return inFreshPage(browser, async (page) => {
    await page.goto(`${origin}/?mock=1&projects=2&onboarding=1`);
    await page.locator(SETUP_DIALOG).waitFor({ timeout: WAIT_MS });
    await page.evaluate(() => window.zenroBench?.reset());
    await page.evaluate(armScanClock);
    await page.getByRole("button", { name: "Get started" }).click();
    await page.keyboard.press("Enter");
    await page.keyboard.press("Enter");
    await page.locator(`${MACHINE_SECTION}:has(${AGENT_ROW})`).nth(1).waitFor({ timeout: WAIT_MS });

    const ms = await page.evaluate(scanPaintMs);
    const machines = await page.locator(MACHINE_SECTION).count();
    const withRows = await page.locator(`${MACHINE_SECTION}:has(${AGENT_ROW})`).count();
    const tasks = await page.evaluate(() => window.zenroBench?.longTasks.slice() ?? []);

    return { ms, machines, withRows, tasks };
  });
}

async function finishSetup(page: Page): Promise<void> {
  for (let key = 0; key < FINISH_KEYS; key += 1) {
    if ((await page.locator(SETUP_DIALOG).count()) === 0) {
      return;
    }

    await page.keyboard.press("Enter");
    await page.waitForTimeout(80);
  }

  throw new Error(`setup was still open after ${FINISH_KEYS} Enter presses`);
}

/* an existing user, then a finished first run followed by a normal load */
async function requestCounts(browser: Browser, origin: string): Promise<[number, number]> {
  const existing = await inFreshPage(browser, async (page, requests) => {
    await page.goto(`${origin}/?mock=1&projects=2`);
    await page.locator('[data-connection="connected"]').waitFor({ timeout: WAIT_MS });

    return setupRequests(requests);
  });
  const afterDone = await inFreshPage(browser, async (page, requests) => {
    await page.goto(`${origin}/?mock=1&projects=2&onboarding=1`);
    await page.locator(SETUP_DIALOG).waitFor({ timeout: WAIT_MS });
    await finishSetup(page);
    requests.length = 0;
    await page.goto(`${origin}/?mock=1&projects=2`);
    await page.locator('[data-connection="connected"]').waitFor({ timeout: WAIT_MS });

    return setupRequests(requests);
  });

  return [existing, afterDone];
}

export async function runOnboarding(
  browser: Browser,
  origin: string,
  samples: number,
): Promise<OnboardingResult> {
  const welcome = await welcomeSamples(browser, origin, samples);
  const scans = await repeat(samples, () => scanSample(browser, origin));
  const [existing, afterDone] = await requestCounts(browser, origin);

  return {
    welcomeColdMs: welcome.coldMs,
    welcomeMs: welcome.warmMs,
    scanMs: scans.map((scan) => scan.ms),
    machines: Math.min(...scans.map((scan) => scan.machines)),
    machinesWithRows: Math.min(...scans.map((scan) => scan.withRows)),
    stepTasks: scans.flatMap((scan) => scan.tasks),
    setupRequestsExistingUser: existing,
    setupRequestsAfterDone: afterDone,
  };
}

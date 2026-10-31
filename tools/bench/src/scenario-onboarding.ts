import type { Browser, Page } from "playwright";

import {
  AGENT_ROW,
  MACHINE_SECTION,
  SETUP_DIALOG,
  SETUP_MODULE,
  WELCOME_TITLE,
  AGENTS_TITLE,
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
/* the spec's scan budget */
const ARRIVAL_DWELL_MS = 2_000;

export type OnboardingResult = {
  /* shell mounted to Welcome painted, one fresh browser context each */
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

/* a fresh context: no HTTP cache and no saved snapshot, as the spec asks */
async function welcomeSample(browser: Browser, origin: string): Promise<number> {
  return inFreshPage(browser, async (page) => {
    await page.goto(`${origin}/?mock=1&seed=0`);
    await page.locator(WELCOME_TITLE).waitFor({ timeout: WAIT_MS });

    return page.evaluate(welcomePaintMs);
  });
}

async function scanSample(
  browser: Browser,
  origin: string,
): Promise<{ ms: number; tasks: LongTask[] }> {
  return inFreshPage(browser, async (page) => {
    await page.goto(`${origin}/?mock=1&projects=2&onboarding=1`);
    await page.locator(SETUP_DIALOG).waitFor({ timeout: WAIT_MS });
    await page.evaluate(() => window.markhorBench?.reset());
    await page.evaluate(armScanClock);
    await page.getByRole("button", { name: "Get started" }).click();
    await page.keyboard.press("Enter");
    await page.keyboard.press("Enter");
    await page.keyboard.press("Enter");
    await page.locator(`${MACHINE_SECTION}:has(${AGENT_ROW})`).nth(1).waitFor({ timeout: WAIT_MS });

    const ms = await page.evaluate(scanPaintMs);
    const tasks = await page.evaluate(() => window.markhorBench?.longTasks.slice() ?? []);

    return { ms, tasks };
  });
}

/* the scan starts at Look; a person spends the scan budget there before Agents */
async function arrivalSample(
  browser: Browser,
  origin: string,
): Promise<{ machines: number; withRows: number }> {
  return inFreshPage(browser, async (page) => {
    await page.goto(`${origin}/?mock=1&projects=2&onboarding=1`);
    await page.locator(SETUP_DIALOG).waitFor({ timeout: WAIT_MS });
    await page.getByRole("button", { name: "Get started" }).click();
    await page.keyboard.press("Enter");
    await page.waitForTimeout(ARRIVAL_DWELL_MS);
    await page.keyboard.press("Enter");
    await page.keyboard.press("Enter");
    await page.locator(AGENTS_TITLE).waitFor({ timeout: WAIT_MS });

    /* counted at once: waiting here would hide an empty list */
    return {
      machines: await page.locator(MACHINE_SECTION).count(),
      withRows: await page.locator(`${MACHINE_SECTION}:has(${AGENT_ROW})`).count(),
    };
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
  const welcomeMs = await repeat(samples, () => welcomeSample(browser, origin));
  const scans = await repeat(samples, () => scanSample(browser, origin));
  const arrivals = await repeat(samples, () => arrivalSample(browser, origin));
  const [existing, afterDone] = await requestCounts(browser, origin);

  return {
    welcomeMs,
    scanMs: scans.map((scan) => scan.ms),
    machines: Math.min(...arrivals.map((arrival) => arrival.machines)),
    machinesWithRows: Math.min(...arrivals.map((arrival) => arrival.withRows)),
    stepTasks: scans.flatMap((scan) => scan.tasks),
    setupRequestsExistingUser: existing,
    setupRequestsAfterDone: afterDone,
  };
}

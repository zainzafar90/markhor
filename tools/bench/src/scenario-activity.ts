import type { Browser, Page } from "playwright";

import { createConversation, sendText, waitIdle } from "./bench-api.ts";
import { withClient, type BenchClient } from "./bench-browser.ts";
import type { PassResult } from "./bench-gates-activity.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { sleep } from "./bench-stats.ts";
import { armLabelProbe, readCounters, resetCounters } from "./page-activity.ts";

const RATE = 100;
const LEAD_SECONDS = 3;
const RELOAD_RUN_SECONDS = 20;
const END_TIMEOUT_MS = 60_000;
const LINE_TIMEOUT_MS = 15_000;
const ELAPSED = /^(?:(\d+)h )?(?:(\d+)m )?(\d+)s$/;

export type ActivityRun = {
  collapsed: PassResult;
  expanded: PassResult;
  lineNodes: number;
  reload: { shownSeconds: number; ageSeconds: number };
};

function directive(seconds: number): string {
  return `[fake:work=${seconds}@${RATE}]`;
}

function startRenderCounter(page: Page): void {
  void page.addInitScript(() => {
    window.markhorRenders = {};
  });
}

async function lineShown(page: Page): Promise<void> {
  await page.locator(".activity-toggle").waitFor({ timeout: LINE_TIMEOUT_MS });
}

async function setExpanded(page: Page, wanted: boolean): Promise<void> {
  const toggle = page.locator(".activity-toggle");
  const now = (await toggle.getAttribute("aria-expanded")) === "true";

  if (now !== wanted) {
    await toggle.click();
  }
}

/* in page: elements in the collapsed line */
function lineElements(): number {
  return document.querySelectorAll(".activity-line, .activity-line *").length;
}

/* one streamed run, measured after a lead-in so the line is warm */
async function measuredPass(
  client: BenchClient,
  server: MarkhorServer,
  chat: string,
  seconds: number,
  expanded: boolean,
): Promise<{ pass: PassResult; lineNodes: number }> {
  const { page } = client;

  await sendText(server, chat, `measure ${directive(seconds)}`);
  await lineShown(page);
  await setExpanded(page, expanded);
  await page.evaluate(armLabelProbe);
  await sleep(LEAD_SECONDS * 1_000);

  const lineNodes = expanded ? 0 : await page.evaluate(lineElements);
  const startedAt = Date.now();

  await page.evaluate(resetCounters);
  await sleep((seconds - LEAD_SECONDS - 2) * 1_000);

  const windowMs = Date.now() - startedAt;
  const reading = await page.evaluate(readCounters);

  await waitIdle(server, [chat], END_TIMEOUT_MS, "the activity run to finish");

  return { pass: { windowMs, ...reading }, lineNodes };
}

function parseElapsed(text: string): number {
  const match = ELAPSED.exec(text.trim());

  if (match === null) {
    throw new Error(`elapsed text ${JSON.stringify(text)} is not a formatElapsed value`);
  }

  const [, hours, minutes, seconds] = match;

  return Number(hours ?? 0) * 3_600 + Number(minutes ?? 0) * 60 + Number(seconds);
}

/* B2: a reload mid-run still shows the run's real age */
async function reloadCheck(client: BenchClient, server: MarkhorServer, chat: string) {
  const sentAt = Date.now();

  await sendText(server, chat, `reload ${directive(RELOAD_RUN_SECONDS)}`);
  await lineShown(client.page);
  await sleep(5_000);
  await client.page.reload();
  await client.waitConnected();
  await client.page.locator(".activity-line .run-elapsed").waitFor({ timeout: LINE_TIMEOUT_MS });

  const text = await client.page.locator(".activity-line .run-elapsed").innerText();
  const ageSeconds = (Date.now() - sentAt) / 1_000;

  await waitIdle(server, [chat], END_TIMEOUT_MS, "the reload run to finish");

  return { shownSeconds: parseElapsed(text), ageSeconds };
}

/* S28: collapsed and expanded passes at 100 thought deltas/s, then a reload */
export async function runActivity(
  browser: Browser,
  server: MarkhorServer,
  seconds: number,
): Promise<ActivityRun> {
  const chat = await createConversation(server, "Activity line");

  return withClient(
    browser,
    server,
    chat,
    async (client) => {
      const collapsed = await measuredPass(client, server, chat, seconds, false);
      const expanded = await measuredPass(client, server, chat, seconds, true);
      const reload = await reloadCheck(client, server, chat);

      return {
        collapsed: collapsed.pass,
        expanded: expanded.pass,
        lineNodes: collapsed.lineNodes,
        reload,
      };
    },
    { beforeGoto: startRenderCounter },
  );
}

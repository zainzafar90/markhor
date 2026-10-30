import type { Browser, Page } from "playwright";

import { createConversation, sendText, waitIdle } from "./bench-api.ts";
import { withClient, type BenchClient } from "./bench-browser.ts";
import type { MarkhorServer } from "./bench-server.ts";
import { repeat, sleep } from "./bench-stats.ts";
import {
  clearSelection,
  readPopoverMutations,
  selectAndMeasure,
  selectionChangeCost,
  watchPopoverMutations,
} from "./page-reply-comments.ts";
import { timeKey } from "./scenario-composer.ts";
import type { KeyPaint } from "./page-probe.ts";

const REPLY = ".assistant-text";
const EVENTS = 2_000;
const TRAY_COMMENTS = 20;
export const STREAM_SECONDS = 6;

export type ReplyCommentsResult = {
  selection: KeyPaint[];
  /* mean ms of one selectionchange outside a reply */
  idleEventMs: number;
  /* S11 with a full tray */
  keys: KeyPaint[];
  /* popover layer mounts or unmounts across a streamed run */
  streamMutations: number;
  streamSeconds: number;
};

/* S24: select in the newest reply, over and over */
export async function selectionRuns(client: BenchClient, samples: number): Promise<KeyPaint[]> {
  const { page } = client;

  return repeat(samples, async () => {
    await page.evaluate(clearSelection);
    await page.locator(".reply-popover").waitFor({ state: "detached" });

    return page.evaluate(selectAndMeasure);
  });
}

function seedTray(conversation: string): (page: Page) => void {
  const rows = Array.from({ length: TRAY_COMMENTS }, (_, index) => ({
    id: `bench-${index}`,
    quote: `quoted reply text number ${index} that is long enough to be cut in the tray row`,
    comment: `comment ${index}`,
    source: null,
  }));

  return (page) => {
    void page.addInitScript(
      ([key, value]) => window.localStorage.setItem(key ?? "", value ?? ""),
      [`markhor.reply-comments:${conversation}`, JSON.stringify(rows)],
    );
  };
}

const TEXT = "refactor the queue so retries keep their command id ";

/* S11's keystroke path with a 20-comment tray above the box */
export async function trayKeys(
  browser: Browser,
  server: MarkhorServer,
  conversation: string,
  keystrokes: number,
): Promise<KeyPaint[]> {
  return withClient(
    browser,
    server,
    conversation,
    async ({ page }) => {
      const box = ".composer-input";
      const chars = [...TEXT.repeat(Math.ceil(keystrokes / TEXT.length))].slice(0, keystrokes);

      await page
        .locator(".reply-tray-item")
        .nth(TRAY_COMMENTS - 1)
        .waitFor();
      await page.click(box);

      return repeat(chars.length, () =>
        timeKey(page, { wait: { kind: "render" }, endsOn: "input" }, () =>
          page.keyboard.type(chars.shift() ?? " "),
        ),
      );
    },
    { beforeGoto: seedTray(conversation) },
  );
}

/* a selection stays up while 80 tokens a second stream below it */
export async function streamMutations(browser: Browser, live: MarkhorServer): Promise<number> {
  const chat = await createConversation(live, "Reply comments stream");

  /* long enough to overflow, so the stream below does not scroll it */
  await sendText(live, chat, "first reply to quote [fake:stream=2@1000]");
  await waitIdle(live, [chat], 60_000, "the first reply to finish");

  return withClient(browser, live, chat, async (client) => {
    const { page } = client;

    await page.locator(REPLY).first().waitFor();
    await page.locator(".transcript").evaluate((element) => element.scrollTo(0, 0));
    await page.evaluate(selectAndMeasure);
    await page.evaluate(watchPopoverMutations);
    await sendText(live, chat, `stream [fake:stream=${STREAM_SECONDS}@80]`);
    await sleep((STREAM_SECONDS + 1) * 1_000);
    await waitIdle(live, [chat], 60_000, "the streamed reply to finish");

    return page.evaluate(readPopoverMutations);
  });
}

export async function runIdleCost(client: BenchClient): Promise<number> {
  return client.page.evaluate(selectionChangeCost, EVENTS);
}

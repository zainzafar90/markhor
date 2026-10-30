import type { Page } from "playwright";

import type { BenchClient } from "./bench-browser.ts";
import { loadOlderInPage } from "./page-actions.ts";
import { repeat } from "./bench-stats.ts";
import { pageShortcut } from "./bench-shortcut-key.ts";
import { armKeyPaint, keyPaintResult, type KeyArm } from "./page-composer.ts";
import type { KeyPaint } from "./page-probe.ts";

const PAGE_TIMEOUT_MS = 15_000;
const PAGE_BLOCKS = 100;
const TEXT = "refactor the queue so retries keep their command id and never double send ";
const SLASH_RUNS = 20;
const RECALL_RUNS = 50;
const STASH_RUNS = 10;

export type ComposerResult = {
  loadedBlocks: number;
  keys: KeyPaint[];
  slash: KeyPaint[];
  recall: KeyPaint[];
  stash: KeyPaint[];
};

export async function timeKey(
  page: Page,
  arm: KeyArm,
  press: () => Promise<void>,
): Promise<KeyPaint> {
  await page.evaluate(armKeyPaint, arm);
  await press();

  return page.evaluate(keyPaintResult);
}

/* every page, so history holds every prompt */
async function loadAll(client: BenchClient): Promise<number> {
  let loaded = 0;

  for (;;) {
    const next = await client.page.evaluate(loadOlderInPage, PAGE_TIMEOUT_MS);

    /* a short page was the oldest one */
    if (next - loaded < PAGE_BLOCKS) {
      return next;
    }

    loaded = next;
  }
}

const STASH_LOAD_TIMEOUT_MS = 10_000;

/* a save needs the stash list loaded, and opening it once loads it */
async function loadStashList(page: Page, box: string): Promise<void> {
  await page.fill(box, "open the stash");
  await page.keyboard.press(await pageShortcut(page, "s"));
  await page
    .getByText("Loading stashed drafts…")
    .waitFor({ state: "detached", timeout: STASH_LOAD_TIMEOUT_MS });
  await page.keyboard.press("Escape");
}

/* S11: typing, / menu, ArrowUp recall and stash in a long chat */
export async function runComposer(
  client: BenchClient,
  keystrokes: number,
): Promise<ComposerResult> {
  const { page } = client;
  const box = ".composer-input";
  const loadedBlocks = await loadAll(client);
  const chars = [...TEXT.repeat(Math.ceil(keystrokes / TEXT.length))].slice(0, keystrokes);

  await page.click(box);
  await page.fill(box, "");

  const keys = await repeat(chars.length, () => {
    const char = chars.shift() ?? " ";

    return timeKey(page, { wait: { kind: "render" }, endsOn: "input" }, () =>
      page.keyboard.type(char),
    );
  });
  const slash = await repeat(SLASH_RUNS, async () => {
    await page.fill(box, "");

    return timeKey(page, { wait: { kind: "rows", query: "" }, endsOn: "input" }, () =>
      page.keyboard.press("/"),
    );
  });
  const recall = await repeat(RECALL_RUNS, async () => {
    await page.fill(box, "");

    return timeKey(page, { wait: { kind: "changed" }, endsOn: "keydown" }, () =>
      page.keyboard.press("ArrowUp"),
    );
  });
  await loadStashList(page, box);

  const stashKey = await pageShortcut(page, "s");

  const stash = await repeat(STASH_RUNS, async () => {
    await page.fill(box, `stash me ${Date.now()}`);

    return timeKey(page, { wait: { kind: "value", equals: "" }, endsOn: "keydown" }, () =>
      page.keyboard.press(stashKey),
    );
  });

  return { loadedBlocks, keys, slash, recall, stash };
}

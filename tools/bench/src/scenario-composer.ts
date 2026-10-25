import type { Page } from "playwright";

import type { BenchClient } from "./bench-browser.ts";
import { loadOlderInPage } from "./page-actions.ts";
import { armKeyPaint, keyPaintResult, type KeyArm, type KeyPaint } from "./page-composer.ts";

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

async function repeat(runs: number, one: () => Promise<KeyPaint>): Promise<KeyPaint[]> {
  const samples: KeyPaint[] = [];

  for (let run = 0; run < runs; run += 1) {
    samples.push(await one());
  }

  return samples;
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
  const stash = await repeat(STASH_RUNS, async () => {
    await page.fill(box, `stash me ${Date.now()}`);

    return timeKey(page, { wait: { kind: "value", equals: "" }, endsOn: "keydown" }, () =>
      page.keyboard.press("Control+s"),
    );
  });

  return { loadedBlocks, keys, slash, recall, stash };
}

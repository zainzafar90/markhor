import type { Page } from "playwright";

import { repeat } from "./bench-stats.ts";
import {
  COLD_OPEN_LIMIT_MS,
  SHORTCUT_BUTTON,
  SHORTCUT_LIST,
  timeShortcutsOpen,
} from "./page-shortcuts.ts";

const WARM_OPEN_LIMIT_MS = 5_000;

export type ShortcutsPageResult = {
  /* the first open fetches the lazy chunk */
  coldOpenMs: number;
  warmOpenMs: number[];
  rows: number;
  /* the page left nothing in the document after it closed */
  closedClean: boolean;
};

async function openSettings(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Settings", exact: true }).first().click();
  await page.locator(SHORTCUT_BUTTON).waitFor();
}

async function closePage(page: Page): Promise<void> {
  await page.keyboard.press("Escape");
  await page.locator(SHORTCUT_LIST).waitFor({ state: "detached" });
}

export async function runShortcutsPage(page: Page, opens: number): Promise<ShortcutsPageResult> {
  await openSettings(page);

  const coldOpenMs = await page.evaluate(timeShortcutsOpen, COLD_OPEN_LIMIT_MS);
  const rows = await page.locator(`${SHORTCUT_LIST} .shortcut-picker`).count();

  await closePage(page);

  const warmOpenMs = await repeat(opens, async () => {
    const took = await page.evaluate(timeShortcutsOpen, WARM_OPEN_LIMIT_MS);

    await closePage(page);

    return took;
  });

  return {
    coldOpenMs,
    warmOpenMs,
    rows,
    closedClean: (await page.locator("dialog[open]").count()) === 0,
  };
}

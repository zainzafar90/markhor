import type { Browser, Page } from "playwright";

import { engineOf, type Engine } from "./bench-engine.ts";
import { withMockPage } from "./bench-web-only.ts";

/* throws when the page is wrong */
export type Check = {
  name: string;
  run(page: Page): Promise<void>;
};

export type CheckRow = {
  name: string;
  engine: Engine;
  pass: boolean;
  detail: string;
};

function firstLine(error: unknown): string {
  const text = error instanceof Error ? error.message : String(error);

  return text.split("\n")[0] ?? text;
}

export async function settle(check: Check, page: Page, engine: Engine): Promise<CheckRow> {
  try {
    await check.run(page);

    return { name: check.name, engine, pass: true, detail: "ok" };
  } catch (error) {
    return { name: check.name, engine, pass: false, detail: firstLine(error) };
  }
}

/* a fresh mock page per check */
export async function runChecks(
  browser: Browser,
  origin: string,
  checks: readonly Check[],
): Promise<CheckRow[]> {
  const engine = engineOf(browser);
  const rows: CheckRow[] = [];

  for (const check of checks) {
    rows.push(await withMockPage(browser, origin, (page) => settle(check, page, engine)));
  }

  return rows;
}

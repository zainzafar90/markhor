import type { Page } from "playwright";

export function shortcutKey(key: string, userAgent: string): string {
  const modifier = /Mac|iPhone|iPad/.test(userAgent) ? "Meta" : "Control";

  return `${modifier}+${key}`;
}

export async function pageShortcut(page: Page, key: string): Promise<string> {
  return shortcutKey(key, await page.evaluate(() => navigator.userAgent));
}

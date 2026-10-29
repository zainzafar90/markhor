import type { Request } from "playwright";

import type { BenchClient } from "./bench-browser.ts";
import { sleep } from "./bench-stats.ts";
import { switchInFrameInPage } from "./page-switch.ts";

/* where the pointer rests when not hovering a row */
const AWAY = { x: 900, y: 400 };

export type PreloadResult = {
  chats: number;
  dwellMs: number;
  preloadedMs: number[];
  hoverFetches: number;
  coldMs: number[];
};

function latestPageOf(request: Request): string | null {
  const url = new URL(request.url());
  const match = /^\/v1\/conversations\/([^/]+)\/blocks$/.exec(url.pathname);

  return match?.[1] !== undefined && !url.searchParams.has("before") ? match[1] : null;
}

/* S7: each switch targets the least recently used chat, so it is cold */
export async function runPreloadedSwitches(
  client: BenchClient,
  ids: readonly string[],
  switches: number,
  dwellMs: number,
): Promise<PreloadResult> {
  const { page } = client;
  const requested: string[] = [];
  const onRequest = (request: Request): void => {
    const id = latestPageOf(request);

    if (id !== null) {
      requested.push(id);
    }
  };
  const result: PreloadResult = {
    chats: ids.length,
    dwellMs,
    preloadedMs: [],
    hoverFetches: 0,
    coldMs: [],
  };

  page.on("request", onRequest);

  try {
    for (let index = 0; index < 2 * switches; index += 1) {
      const target = ids[(index + 1) % ids.length] ?? "";
      const hover = index < switches;

      requested.length = 0;

      if (hover) {
        const card = `:is(.conversation-row, .deck-card-open)[data-conversation-id="${target}"]`;

        /* the deck shows a chat on deck or shelf */
        if ((await page.locator(card).count()) === 0) {
          await page.locator(".deck-pills button:not([aria-pressed='true'])").first().click();
          await page.locator(card).waitFor();
          requested.length = 0;
        }

        await page.hover(card);
        await sleep(dwellMs);
        result.hoverFetches += requested.includes(target) ? 1 : 0;
      } else {
        await page.mouse.move(AWAY.x, AWAY.y);
      }

      const ms = await page.evaluate(switchInFrameInPage, target);

      (hover ? result.preloadedMs : result.coldMs).push(ms);
    }
  } finally {
    page.off("request", onRequest);
  }

  return result;
}

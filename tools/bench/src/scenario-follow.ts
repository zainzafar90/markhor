import type { Browser } from "playwright";

import { createConversation, sendText } from "./bench-api.ts";
import { openClient } from "./bench-browser.ts";
import type { ZenroServer } from "./bench-server.ts";
import { sleep } from "./bench-stats.ts";

const SAMPLE_MS = 4_000;
const SCROLL_UP_PX = 300;

export type FollowResult = {
  paintedFrames: number;
  framesOffBottom: number;
  worstGapPx: number;
  gapAfterScrollUpPx: number;
  shrinkFrames: number;
  worstShrinkPx: number;
};

type Pinned = { frames: number; off: number; worst: number; shrinks: number; worstShrink: number };

/* reads after paint; rAF alone sees unpainted layout */
function samplePinned(sampleMs: number): Promise<Pinned> {
  const view = document.querySelector(".transcript");

  if (!(view instanceof HTMLElement)) {
    throw new Error("transcript viewport missing");
  }

  return (async () => {
    const end = performance.now() + sampleMs;
    let frames = 0;
    let off = 0;
    let worst = 0;
    let shrinks = 0;
    let worstShrink = 0;
    let height = view.scrollHeight;

    while (performance.now() < end) {
      await new Promise<void>((done) => requestAnimationFrame(() => setTimeout(done, 0)));

      const gap = view.scrollHeight - view.clientHeight - view.scrollTop;

      const shrink = height - view.scrollHeight;

      frames += 1;
      height = view.scrollHeight;

      if (shrink > 1) {
        shrinks += 1;
        worstShrink = Math.max(worstShrink, shrink);
      }

      if (gap > 2) {
        off += 1;
        worst = Math.max(worst, gap);
      }
    }

    return { frames, off, worst: Math.round(worst), shrinks, worstShrink: Math.round(worstShrink) };
  })();
}

function gapNow(): number {
  const view = document.querySelector(".transcript");

  return view instanceof HTMLElement
    ? Math.round(view.scrollHeight - view.clientHeight - view.scrollTop)
    : Number.NaN;
}

/* S8: the bottom stays pinned while a reply streams */
export async function runFollow(
  browser: Browser,
  server: ZenroServer,
  sampleMs: number = SAMPLE_MS,
): Promise<FollowResult> {
  const id = await createConversation(server, "Follow chat");
  const client = await openClient(browser, server, id);

  try {
    await sendText(server, id, "Follow [fake:stream=10@300]");
    await sleep(1_000);

    const pinned = await client.page.evaluate(samplePinned, sampleMs);

    await client.page.mouse.move(400, 300);
    await client.page.mouse.wheel(0, -SCROLL_UP_PX);
    await sleep(1_000);

    return {
      paintedFrames: pinned.frames,
      framesOffBottom: pinned.off,
      worstGapPx: pinned.worst,
      gapAfterScrollUpPx: await client.page.evaluate(gapNow),
      shrinkFrames: pinned.shrinks,
      worstShrinkPx: pinned.worstShrink,
    };
  } finally {
    await client.close();
  }
}

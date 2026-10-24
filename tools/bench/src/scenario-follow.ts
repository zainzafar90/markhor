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
};

/* reads after paint; rAF alone sees unpainted layout */
function samplePinned(sampleMs: number): Promise<{ frames: number; off: number; worst: number }> {
  const view = document.querySelector(".transcript");

  if (!(view instanceof HTMLElement)) {
    throw new Error("transcript viewport missing");
  }

  return (async () => {
    const end = performance.now() + sampleMs;
    let frames = 0;
    let off = 0;
    let worst = 0;

    while (performance.now() < end) {
      await new Promise<void>((done) => requestAnimationFrame(() => setTimeout(done, 0)));

      const gap = view.scrollHeight - view.clientHeight - view.scrollTop;

      frames += 1;

      if (gap > 2) {
        off += 1;
        worst = Math.max(worst, gap);
      }
    }

    return { frames, off, worst: Math.round(worst) };
  })();
}

function gapNow(): number {
  const view = document.querySelector(".transcript");

  return view instanceof HTMLElement
    ? Math.round(view.scrollHeight - view.clientHeight - view.scrollTop)
    : Number.NaN;
}

/* S8: the bottom stays pinned while a reply streams */
export async function runFollow(browser: Browser, server: ZenroServer): Promise<FollowResult> {
  const id = await createConversation(server, "Follow chat");
  const client = await openClient(browser, server, id);

  try {
    await sendText(server, id, "Follow [fake:stream=10@300]");
    await sleep(1_000);

    const pinned = await client.page.evaluate(samplePinned, SAMPLE_MS);

    await client.page.mouse.move(400, 300);
    await client.page.mouse.wheel(0, -SCROLL_UP_PX);
    await sleep(1_000);

    return {
      paintedFrames: pinned.frames,
      framesOffBottom: pinned.off,
      worstGapPx: pinned.worst,
      gapAfterScrollUpPx: await client.page.evaluate(gapNow),
    };
  } finally {
    await client.close();
  }
}

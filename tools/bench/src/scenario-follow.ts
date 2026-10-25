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
  tailOverlapFrames: number;
};

export type Pinned = {
  frames: number;
  off: number;
  worst: number;
  shrinks: number;
  worstShrink: number;
  overlaps: number;
};

/* reads each frame's last layout, the one that paints */
export function samplePinned(sampleMs: number): Promise<Pinned> {
  const view = document.querySelector(".transcript");

  if (!(view instanceof HTMLElement)) {
    throw new Error("transcript viewport missing");
  }

  const pinned: Pinned = { frames: 0, off: 0, worst: 0, shrinks: 0, worstShrink: 0, overlaps: 0 };
  const end = performance.now() + sampleMs;
  const tick = document.createElement("div");
  let height = view.scrollHeight;

  tick.style.cssText = "position:fixed;top:0;left:0;width:1px;height:1px;pointer-events:none";
  document.body.append(tick);

  const read = (): void => {
    const gap = view.scrollHeight - view.clientHeight - view.scrollTop;
    const shrink = height - view.scrollHeight;
    const lastRow = view.querySelector(".transcript-canvas")?.lastElementChild;
    const tail = view.querySelector(".transcript-tail");

    pinned.frames += 1;
    height = view.scrollHeight;

    if (shrink > 1) {
      pinned.shrinks += 1;
      pinned.worstShrink = Math.max(pinned.worstShrink, Math.round(shrink));
    }

    if (gap > 2) {
      pinned.off += 1;
      pinned.worst = Math.max(pinned.worst, Math.round(gap));
    }

    if (lastRow && tail) {
      const overlap = lastRow.getBoundingClientRect().bottom - tail.getBoundingClientRect().top;

      pinned.overlaps += overlap > 1 ? 1 : 0;
    }
  };

  return new Promise((done) => {
    /* made after the app's observers, so it runs last */
    const observer = new ResizeObserver(() => {
      read();

      if (performance.now() >= end) {
        observer.disconnect();
        tick.remove();
        done(pinned);
        return;
      }

      requestAnimationFrame(() => {
        tick.style.width = tick.style.width === "1px" ? "2px" : "1px";
      });
    });

    observer.observe(tick);
  });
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
      tailOverlapFrames: pinned.overlaps,
    };
  } finally {
    await client.close();
  }
}

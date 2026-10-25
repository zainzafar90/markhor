import type { Browser } from "playwright";

import { createConversation, sendText } from "./bench-api.ts";
import { openClient } from "./bench-browser.ts";
import type { ZenroServer } from "./bench-server.ts";
import { sleep } from "./bench-stats.ts";
import { samplePaintedFrames } from "./page-paint-sampler.ts";

const SAMPLE_MS = 4_000;
const SCROLL_UP_PX = 300;
const HOLD_MS = 1_000;
const SETTLE_TIMEOUT_MS = 2_000;

export type FollowResult = {
  paintedFrames: number;
  framesOffBottom: number;
  worstGapPx: number;
  gapAfterScrollUpPx: number;
  shrinkFrames: number;
  worstShrinkPx: number;
  tailOverlapFrames: number;
  validTargetFrames: number;
  missingTargetFrames: number;
  anchorDriftPx: number;
};

function gapNow(): number {
  const view = document.querySelector(".transcript");

  return view instanceof HTMLElement
    ? Math.round(view.scrollHeight - view.clientHeight - view.scrollTop)
    : Number.NaN;
}

/* the wheel can animate; false if still moving at the timeout */
function waitScrollSettled(timeoutMs: number): Promise<boolean> {
  const view = document.querySelector(".transcript");

  if (!(view instanceof HTMLElement)) {
    throw new Error("transcript viewport missing");
  }

  const end = performance.now() + timeoutMs;

  return new Promise((done) => {
    let last = view.scrollTop;
    let still = 0;

    const frame = (): void => {
      still = view.scrollTop === last ? still + 1 : 0;
      last = view.scrollTop;

      if (still >= 5) {
        done(true);
      } else if (performance.now() > end) {
        done(false);
      } else {
        requestAnimationFrame(frame);
      }
    };

    requestAnimationFrame(frame);
  });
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

    const pinned = await client.page.evaluate(samplePaintedFrames, {
      sampleMs,
      streaming: true,
      anchored: false,
    });

    await client.page.mouse.move(400, 300);
    await client.page.mouse.wheel(0, -SCROLL_UP_PX);
    /* the drift gate still judges a moving view */
    if (!(await client.page.evaluate(waitScrollSettled, SETTLE_TIMEOUT_MS))) {
      console.warn(`bench: S8 transcript still scrolling ${SETTLE_TIMEOUT_MS} ms after the wheel`);
    }

    const held = await client.page.evaluate(samplePaintedFrames, {
      sampleMs: HOLD_MS,
      streaming: false,
      anchored: true,
    });

    return {
      paintedFrames: pinned.frames,
      framesOffBottom: pinned.off,
      worstGapPx: pinned.worst,
      gapAfterScrollUpPx: await client.page.evaluate(gapNow),
      shrinkFrames: pinned.shrinks,
      worstShrinkPx: pinned.worstShrink,
      tailOverlapFrames: pinned.overlaps,
      validTargetFrames: pinned.validFrames,
      missingTargetFrames: pinned.missingFrames,
      anchorDriftPx: held.frames > 0 ? held.driftPx : Infinity,
    };
  } finally {
    await client.close();
  }
}

import type { Browser } from "playwright";

import { createConversation, sendText } from "./bench-api.ts";
import { openClient } from "./bench-browser.ts";
import type { ZenroServer } from "./bench-server.ts";
import { sleep } from "./bench-stats.ts";
import { samplePaintedFrames } from "./page-paint-sampler.ts";

/* like a web font swap: every row rewraps at once */
const SPACINGS = ["1px", "0px", "2px", "0px", "1px"];
const STEP_MS = 300;
const SETTLE_MS = 1_000;
const FIRST_REPLY_TIMEOUT_MS = 30_000;
const LONG_MESSAGE = "wrap ".repeat(120);

export type ReflowFollowResult = {
  frames: number;
  framesOffBottom: number;
  worstGapPx: number;
  gapAfterPx: number;
};

function gapNow(): number {
  const view = document.querySelector(".transcript");

  return view instanceof HTMLElement
    ? Math.round(view.scrollHeight - view.clientHeight - view.scrollTop)
    : Number.NaN;
}

function setLetterSpacing(value: string): void {
  const canvas = document.querySelector(".transcript-canvas");

  if (!(canvas instanceof HTMLElement)) {
    throw new Error("transcript canvas missing");
  }

  canvas.style.letterSpacing = value;
}

/* S8: rows above the fold and at the bottom resize in one pass */
export async function runReflowFollow(
  browser: Browser,
  server: ZenroServer,
): Promise<ReflowFollowResult> {
  const id = await createConversation(server, "Reflow follow chat");
  const client = await openClient(browser, server, id);

  try {
    await sendText(server, id, `First ${LONG_MESSAGE}[fake:stream=1@300]`);
    await client.page
      .locator(".run-worked, .transcript-end")
      .first()
      .waitFor({ timeout: FIRST_REPLY_TIMEOUT_MS });
    await sendText(server, id, `Follow ${LONG_MESSAGE}[fake:stream=6@300]`);
    await sleep(1_500);

    const sampling = client.page.evaluate(samplePaintedFrames, {
      sampleMs: SPACINGS.length * STEP_MS,
      streaming: false,
      anchored: false,
    });

    for (const spacing of SPACINGS) {
      await client.page.evaluate(setLetterSpacing, spacing);
      await sleep(STEP_MS);
    }

    const sample = await sampling;

    await sleep(SETTLE_MS);

    return {
      frames: sample.frames,
      framesOffBottom: sample.off,
      worstGapPx: sample.worst,
      gapAfterPx: await client.page.evaluate(gapNow),
    };
  } finally {
    await client.close();
  }
}

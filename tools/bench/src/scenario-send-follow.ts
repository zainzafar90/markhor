import type { Browser } from "playwright";

import { createConversation, sendText } from "./bench-api.ts";
import { openClient } from "./bench-browser.ts";
import type { ZenroServer } from "./bench-server.ts";
import { samplePaintedFrames } from "./page-paint-sampler.ts";

const SAMPLE_MS = 1_500;
const FIRST_REPLY_TIMEOUT_MS = 30_000;

export type SendFollowResult = {
  paintedFrames: number;
  framesOffBottom: number;
  worstGapPx: number;
};

/* S8: sending from the composer keeps the bottom pinned */
export async function runSendFollow(
  browser: Browser,
  server: ZenroServer,
): Promise<SendFollowResult> {
  const id = await createConversation(server, "Send follow chat");
  const client = await openClient(browser, server, id);

  try {
    await sendText(server, id, "Fill [fake:stream=2@300]");
    await client.page
      .locator(".run-worked, .transcript-end")
      .first()
      .waitFor({ timeout: FIRST_REPLY_TIMEOUT_MS });
    await client.page.fill(".composer-input", "Next [fake:stream=2@300]");

    /* sampling starts before the key reaches the page */
    const sampling = client.page.evaluate(samplePaintedFrames, {
      sampleMs: SAMPLE_MS,
      streaming: false,
      anchored: false,
    });

    await client.page.press(".composer-input", "Enter");

    const pinned = await sampling;

    return { paintedFrames: pinned.frames, framesOffBottom: pinned.off, worstGapPx: pinned.worst };
  } finally {
    await client.close();
  }
}

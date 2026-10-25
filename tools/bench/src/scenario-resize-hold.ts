import type { Page } from "playwright";

import { sleep } from "./bench-stats.ts";
import { closePanel, readShell } from "./page-layout-probe.ts";
import { samplePaintedFrames } from "./page-paint-sampler.ts";

const SCROLL_UP_PX = 400;
const WHEEL_SETTLE_MS = 800;
const STEP_MS = 100;

export type ResizeHoldResult = { frames: number; driftPx: number; gapAfterPx: number };

function gapNow(): number {
  const view = document.querySelector(".transcript");

  return view instanceof HTMLElement
    ? Math.round(view.scrollHeight - view.clientHeight - view.scrollTop)
    : Number.NaN;
}

/* S17: scrolled up, widening keeps the visible row in place */
export async function holdWhileWidening(
  page: Page,
  widths: readonly number[],
  height: number,
): Promise<ResizeHoldResult> {
  if ((await page.evaluate(readShell)).pane !== "closed") {
    await page.evaluate(closePanel);
  }

  await page.mouse.move(360, height / 2);
  await page.mouse.wheel(0, -SCROLL_UP_PX);
  await sleep(WHEEL_SETTLE_MS);

  const holding = page.evaluate(samplePaintedFrames, {
    sampleMs: (widths.length + 2) * STEP_MS * 2,
    streaming: false,
    anchored: true,
  });

  for (const width of widths) {
    await page.setViewportSize({ width, height });
    await sleep(STEP_MS);
  }

  const held = await holding;

  return {
    frames: held.frames,
    driftPx: held.frames > 0 ? held.driftPx : Infinity,
    gapAfterPx: await page.evaluate(gapNow),
  };
}

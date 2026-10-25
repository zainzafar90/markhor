import type { Page } from "playwright";

import { sleep } from "./bench-stats.ts";
import { closePanel, readShell } from "./page-layout-probe.ts";
import { samplePaintedFrames } from "./page-paint-sampler.ts";

const SCROLL_UP_PX = 400;
const WHEEL_SETTLE_MS = 800;
const STEP_MS = 100;
const SHORTER_BY = 0.6;
const RUN_END_TIMEOUT_MS = 30_000;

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

/* idle, so no stream growth re-pins; a keyboard does this */
export async function pinnedThroughShorterWindow(
  page: Page,
  width: number,
  height: number,
): Promise<number> {
  if ((await page.evaluate(readShell)).pane !== "closed") {
    await page.evaluate(closePanel);
  }

  await page.locator(".run-working").waitFor({ state: "detached", timeout: RUN_END_TIMEOUT_MS });
  await sleep(STEP_MS);

  const sampling = page.evaluate(samplePaintedFrames, {
    sampleMs: STEP_MS * 4,
    streaming: false,
    anchored: false,
  });

  await page.setViewportSize({ width, height: Math.round(height * SHORTER_BY) });
  await sleep(STEP_MS * 2);
  await page.setViewportSize({ width, height });

  const sample = await sampling;

  return sample.frames > 0 ? sample.worst : Infinity;
}

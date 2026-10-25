import type { Page } from "playwright";

type FrameGaps = { gaps: number[]; running: boolean };

declare global {
  interface Window {
    zenroFrameGaps?: FrameGaps;
  }
}

/* runs in the page; must stay self-contained */
function startFrameGapsInPage(): void {
  const state: FrameGaps = { gaps: [], running: true };
  let last = 0;

  const frame = (now: number): void => {
    if (last > 0) {
      state.gaps.push(now - last);
    }

    last = now;

    if (state.running) {
      requestAnimationFrame(frame);
    }
  };

  window.zenroFrameGaps = state;
  requestAnimationFrame(frame);
}

function stopFrameGapsInPage(): number[] | null {
  const state = window.zenroFrameGaps;

  if (state === undefined) {
    return null;
  }

  state.running = false;

  return state.gaps;
}

/* the WebKit stand-in for a Chromium trace */
export async function frameGapsDuring<T>(
  page: Page,
  work: () => Promise<T>,
): Promise<{ value: T; gaps: number[] }> {
  await page.evaluate(startFrameGapsInPage);

  const value = await work();
  const gaps = await page.evaluate(stopFrameGapsInPage);

  if (gaps === null) {
    throw new Error("frame gap sampler was lost; did the page reload?");
  }

  return { value, gaps };
}

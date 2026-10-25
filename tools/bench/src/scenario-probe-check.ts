import type { Browser } from "playwright";

import { samplePaintedFrames } from "./page-paint-sampler.ts";

const SAMPLE_MS = 1_000;
const BAD_GAP_PX = 64;

export type ProbeCheckResult = { frames: number; caught: number };

/* a pinned scroller that a second observer pass knocks off */
const ADVERSARY = `
<div class="transcript" style="height:300px;overflow:auto">
  <div style="height:3000px"></div>
</div>
<div id="first" style="width:10px;height:10px"></div>
<div><div><div><div><div><div id="second" style="width:10px;height:10px"></div></div></div></div></div></div>
`;

function armAdversary(badGap: number): void {
  const view = document.querySelector(".transcript");
  const first = document.getElementById("first");
  const second = document.getElementById("second");

  if (!(view instanceof HTMLElement) || !first || !second) {
    throw new Error("adversary page missing");
  }

  const flips = new Map<HTMLElement, number>();

  const flip = (node: HTMLElement): void => {
    const count = (flips.get(node) ?? 0) + 1;

    flips.set(node, count);
    node.style.width = `${10 + (count % 2)}px`;
  };

  new ResizeObserver(() => flip(second)).observe(first);
  new ResizeObserver(() => {
    view.scrollTop = view.scrollHeight - view.clientHeight - badGap;
  }).observe(second);

  const frame = (): void => {
    view.scrollTop = view.scrollHeight;
    flip(first);
    requestAnimationFrame(frame);
  };

  requestAnimationFrame(frame);
}

/* the sampler must see a state set in a later observer pass */
export async function runProbeCheck(browser: Browser): Promise<ProbeCheckResult> {
  const page = await browser.newPage();

  try {
    await page.setContent(ADVERSARY);
    await page.evaluate(armAdversary, BAD_GAP_PX);

    const sample = await page.evaluate(samplePaintedFrames, {
      sampleMs: SAMPLE_MS,
      streaming: false,
      anchored: false,
    });

    return { frames: sample.frames, caught: sample.worst >= BAD_GAP_PX ? sample.off : 0 };
  } finally {
    await page.close();
  }
}

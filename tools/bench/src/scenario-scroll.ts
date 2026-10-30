import type { BenchClient } from "./bench-browser.ts";
import { loadOlderInPage, openChatInPage, scrollUpInPage } from "./page-actions.ts";
import type { LongTask } from "./page-probe.ts";

const PAGE_TIMEOUT_MS = 15_000;
/* above the app's 800 px load-older edge */
const STOP_PX = 1_000;
/* one extra page covers the rows above STOP_PX */
const EXTRA_BLOCKS = 100;

export type ScrollResult = {
  loadedBlocks: number;
  blocksTraversed: number;
  seconds: number;
  frames: number;
  fps: number;
  pxPerSecond: number;
  longTasks: LongTask[];
};

async function preload(client: BenchClient, target: number): Promise<number> {
  let loaded = 0;

  while (loaded < target) {
    const next = await client.page.evaluate(loadOlderInPage, PAGE_TIMEOUT_MS);

    if (next <= loaded) {
      throw new Error(`history stopped loading at ${next} of ${target} blocks`);
    }

    loaded = next;
  }

  return loaded;
}

/* S2: preload history, then a timed scroll through it */
export async function runScroll(
  client: BenchClient,
  conversationId: string,
  blocks: number,
  seconds: number,
): Promise<ScrollResult> {
  const { page } = client;

  await page.evaluate(openChatInPage, { conversationId, click: true });

  const loadedBlocks = await preload(client, blocks + EXTRA_BLOCKS);
  const run = await page.evaluate(scrollUpInPage, { seconds, stopPx: STOP_PX });
  const longTasks = await page.evaluate(
    ({ from, to }) =>
      (window.markhorBench?.longTasks ?? []).filter((task) => task.start >= from && task.start <= to),
    { from: run.startedAt, to: run.endedAt },
  );
  const elapsed = (run.endedAt - run.startedAt) / 1000;

  return {
    loadedBlocks,
    blocksTraversed: run.firstIndex - run.lastIndex,
    seconds: elapsed,
    frames: run.frames,
    fps: run.frames / elapsed,
    pxPerSecond: run.distancePx / elapsed,
    longTasks,
  };
}

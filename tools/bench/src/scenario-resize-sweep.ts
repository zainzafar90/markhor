import type { Browser, Page } from "playwright";

import { createConversation, sendText } from "./bench-api.ts";
import { openClient } from "./bench-browser.ts";
import type { ZenroServer } from "./bench-server.ts";
import { sleep } from "./bench-stats.ts";
import { traceMainThread, type MainThreadTasks } from "./bench-trace.ts";
import {
  holdWhileWidening,
  pinnedThroughShorterWindow,
  type ResizeHoldResult,
} from "./scenario-resize-hold.ts";
import {
  closePanel,
  openPanelTimed,
  readShell,
  sampleShellBoxes,
  type ShellReading,
} from "./page-layout-probe.ts";
import { samplePaintedFrames } from "./page-paint-sampler.ts";

const FROM_PX = 1_400;
const TO_PX = 700;
const STEPS = 20;
const STEP_MS = 100;
const HEIGHT_PX = 900;
const PRIOR_TURNS = 4;
const LONG_MESSAGE = "wrap ".repeat(120);
const FIRST_REPLY_TIMEOUT_MS = 30_000;
const PANEL_TIMEOUT_MS = 2_000;
const SETTLE_MS = 1_000;
const AFTER_SAMPLE_MS = 500;

export type SweepStep = ShellReading & { width: number };

export type ResizeSweepResult = {
  steps: SweepStep[];
  frames: number;
  framesOffBottom: number;
  worstGapPx: number;
  gapAfterPx: number;
  boxFrames: number;
  worstSettleRun: number;
  lateMoves: string[];
  panelOpenMs: number[];
  tasks: MainThreadTasks;
  hold: ResizeHoldResult;
  /* worst gap while idle and the window gets shorter */
  shorterGapPx: number;
};

export function sweepWidths(): number[] {
  return Array.from({ length: STEPS + 1 }, (_, step) =>
    Math.round(FROM_PX - ((FROM_PX - TO_PX) * step) / STEPS),
  );
}

/* a sheet closed by memory is reopened, so each step has a panel */
async function walk(page: Page): Promise<{ steps: SweepStep[]; panelOpenMs: number[] }> {
  const steps: SweepStep[] = [];
  const panelOpenMs: number[] = [];

  if ((await page.evaluate(readShell)).pane !== "closed") {
    await page.evaluate(closePanel);
    await sleep(STEP_MS);
  }

  for (const width of sweepWidths()) {
    await page.setViewportSize({ width, height: HEIGHT_PX });
    await sleep(STEP_MS);

    if ((await page.evaluate(readShell)).pane === "closed") {
      panelOpenMs.push(await page.evaluate(openPanelTimed, PANEL_TIMEOUT_MS));
      await sleep(STEP_MS);
    }

    steps.push({ width, ...(await page.evaluate(readShell)) });
  }

  return { steps, panelOpenMs };
}

/* S17: sweep 1400 to 700 px while a long chat streams */
export async function runResizeSweep(
  browser: Browser,
  server: ZenroServer,
): Promise<ResizeSweepResult> {
  const id = await createConversation(server, "Resize sweep chat");
  const client = await openClient(browser, server, id);
  const { page } = client;

  try {
    await page.setViewportSize({ width: FROM_PX, height: HEIGHT_PX });

    for (let turn = 0; turn < PRIOR_TURNS; turn += 1) {
      await sendText(server, id, `Turn ${turn} ${LONG_MESSAGE}[fake:stream=1@50]`);
    }

    await page
      .locator(".run-worked")
      .nth(PRIOR_TURNS - 1)
      .waitFor({ timeout: FIRST_REPLY_TIMEOUT_MS * PRIOR_TURNS });
    await sendText(server, id, `Follow ${LONG_MESSAGE}[fake:stream=10@200]`);
    await page.locator(".run-working").first().waitFor({ timeout: FIRST_REPLY_TIMEOUT_MS });
    await sleep(1_000);

    const sampleMs = (STEPS + 1) * (STEP_MS * 3);
    const { value, tasks } = await traceMainThread(browser, page, async () => {
      const painted = page.evaluate(samplePaintedFrames, {
        sampleMs,
        streaming: false,
        anchored: false,
      });
      const boxes = page.evaluate(sampleShellBoxes, sampleMs);
      const walked = await walk(page);

      return { walked, painted: await painted, boxes: await boxes };
    });

    await sleep(SETTLE_MS);

    /* read after observer passes, not between frames */
    const after = await page.evaluate(samplePaintedFrames, {
      sampleMs: AFTER_SAMPLE_MS,
      streaming: false,
      anchored: false,
    });
    const shorterGapPx = await pinnedThroughShorterWindow(page, TO_PX, HEIGHT_PX);
    const hold = await holdWhileWidening(page, sweepWidths().toReversed(), HEIGHT_PX);

    return {
      ...value.walked,
      frames: value.painted.frames,
      framesOffBottom: value.painted.off,
      worstGapPx: value.painted.worst,
      gapAfterPx: after.worst,
      boxFrames: value.boxes.frames,
      worstSettleRun: value.boxes.worstRun,
      lateMoves: value.boxes.lateMoves,
      tasks,
      hold,
      shorterGapPx,
    };
  } finally {
    await client.close();
  }
}

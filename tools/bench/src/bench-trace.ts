import type { Browser, Page } from "playwright";

import { engineOf } from "./bench-engine.ts";
import { sleep } from "./bench-stats.ts";
import { frameGapsDuring } from "./page-frame-gaps.ts";

const CATEGORIES = [
  "toplevel",
  "blink.user_timing",
  "devtools.timeline",
  "disabled-by-default-devtools.timeline",
];
const TASK = "ThreadControllerImpl::RunTask";
/* tracing's own first frames are not the app's */
const START_MARK = "markhor-trace-start";
const WARMUP_MS = 300;
const FRAME_MS = 16;
const VSYNC_MS = 1000 / 60;

type TraceEvent = {
  name?: string;
  ph?: string;
  pid?: number;
  tid?: number;
  ts?: number;
  dur?: number;
};

export type MainThreadTasks = {
  count: number;
  worstMs: number;
  overFrame: number;
  /* the longest steps inside the worst task */
  worstParts: string[];
  /* the 60 longest tasks, longest first */
  heaviestMs: number[];
};

function isTraceEvent(value: unknown): value is TraceEvent {
  return typeof value === "object" && value !== null;
}

function traceEvents(trace: Buffer): TraceEvent[] {
  const parsed: unknown = JSON.parse(trace.toString("utf8"));
  const raw =
    typeof parsed === "object" && parsed !== null && "traceEvents" in parsed
      ? parsed.traceEvents
      : parsed;

  return Array.isArray(raw) ? raw.filter(isTraceEvent) : [];
}

function partsOf(task: TraceEvent, events: readonly TraceEvent[]): string[] {
  const start = task.ts ?? 0;
  const end = start + (task.dur ?? 0);

  return events
    .filter((event) => event !== task && event.name !== TASK)
    .filter((event) => (event.ts ?? -1) >= start && (event.ts ?? 0) <= end)
    .toSorted((left, right) => (right.dur ?? 0) - (left.dur ?? 0))
    .slice(0, 4)
    .map((event) => `${event.name} ${((event.dur ?? 0) / 1000).toFixed(1)} ms`);
}

/* renderer main-thread tasks after the start mark */
export function mainThreadTasks(trace: Buffer): MainThreadTasks {
  const events = traceEvents(trace);
  const mark = events.find((event) => event.name === START_MARK);
  const thread = `${mark?.pid}:${mark?.tid}`;
  const onMain = events.filter(
    (event) =>
      event.ph === "X" &&
      `${event.pid}:${event.tid}` === thread &&
      (event.ts ?? 0) >= (mark?.ts ?? 0),
  );
  const tasks = mark === undefined ? [] : onMain.filter((event) => event.name === TASK);
  const lengths = tasks.map((event) => (event.dur ?? 0) / 1000);
  const worst = tasks.toSorted((left, right) => (right.dur ?? 0) - (left.dur ?? 0))[0];

  return {
    count: lengths.length,
    worstMs: lengths.length === 0 ? Number.NaN : Math.max(...lengths),
    overFrame: lengths.filter((length) => length > FRAME_MS).length,
    worstParts: worst === undefined ? [] : partsOf(worst, onMain),
    heaviestMs: lengths.toSorted((left, right) => right - left).slice(0, 60),
  };
}

/* a gap beyond one frame is main-thread time */
export function gapTasks(gaps: readonly number[]): MainThreadTasks {
  const busy = gaps.map((gap) => Math.max(0, gap - VSYNC_MS));
  const worst = busy.length === 0 ? Number.NaN : Math.max(...busy);

  return {
    count: gaps.length,
    worstMs: worst,
    overFrame: busy.filter((ms) => ms > FRAME_MS).length,
    worstParts: busy.length === 0 ? [] : [`rAF gap ${(worst + VSYNC_MS).toFixed(1)} ms`],
    heaviestMs: busy.toSorted((left, right) => right - left).slice(0, 60),
  };
}

/* WebKit has no trace; it reads rAF gaps */
export async function traceMainThread<T>(
  browser: Browser,
  page: Page,
  work: () => Promise<T>,
): Promise<{ value: T; tasks: MainThreadTasks }> {
  if (engineOf(browser) !== "chromium") {
    const { value, gaps } = await frameGapsDuring(page, work);

    return { value, tasks: gapTasks(gaps) };
  }

  await browser.startTracing(page, { categories: CATEGORIES });

  let value: T;

  try {
    await sleep(WARMUP_MS);
    await page.evaluate((name) => performance.mark(name), START_MARK);
    value = await work();
  } catch (error) {
    await browser.stopTracing();
    throw error;
  }

  return { value, tasks: mainThreadTasks(await browser.stopTracing()) };
}

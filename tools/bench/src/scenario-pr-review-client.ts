import { existsSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

import { REPO_ROOT } from "./bench-entry.ts";
import { sleep, timed } from "./bench-stats.ts";
import {
  createSaveTimer,
  DRAFT_SAVE_MS,
} from "../../../apps/web/src/pull-requests/write/pr-draft-model.ts";

const KEY_MS = 40;
const HANDOFF_RUNS = 50;
const FIXTURE = join(REPO_ROOT, "apps/web/src/pull-requests/handoff/pr-handoff-bench.ts");

export type DraftSaves = { saves: number; seconds: number; minGapMs: number };

async function typeFor(touch: () => void, ms: number): Promise<void> {
  const end = Date.now() + ms;

  while (Date.now() < end) {
    touch();
    await sleep(KEY_MS);
  }
}

/* two typed bursts through the client's own save timer */
export async function draftSaveRate(): Promise<DraftSaves> {
  const stamps: number[] = [];
  const timer = createSaveTimer(() => stamps.push(Date.now()), DRAFT_SAVE_MS);
  const start = Date.now();

  await typeFor(timer.touch, 3_000);
  await sleep(DRAFT_SAVE_MS + 300);
  await typeFor(timer.touch, 1_000);
  await sleep(DRAFT_SAVE_MS + 300);
  timer.cancel();

  const gaps = stamps.slice(1).map((at, index) => at - (stamps[index] ?? at));

  return {
    saves: stamps.length,
    seconds: (Date.now() - start) / 1_000,
    minGapMs: gaps.length === 0 ? Number.POSITIVE_INFINITY : Math.min(...gaps),
  };
}

/* the fixture module stages a 20-thread hand-off; absent until it lands */
export async function handoffTimes(): Promise<number[] | null> {
  if (!existsSync(FIXTURE)) {
    return null;
  }

  const loaded: unknown = await import(pathToFileURL(FIXTURE).href);

  if (typeof loaded !== "object" || loaded === null || !("stageTwentyThreads" in loaded)) {
    return null;
  }

  const stage = loaded.stageTwentyThreads;

  if (typeof stage !== "function") {
    return null;
  }

  const samples: number[] = [];

  for (let run = 0; run < HANDOFF_RUNS; run += 1) {
    samples.push(await timed(async () => stage()));
  }

  return samples;
}

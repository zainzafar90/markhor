import { createActivityIndex } from "../../../apps/web/src/transcript/activity/activity-index.ts";
import { percentile } from "./bench-stats.ts";

const THOUGHT_BYTES = 100 * 1024;
const DELTA = "the quick brown fox jumps over the lazy dog. ";
const RUN = "01920000-0000-7000-8000-00000000b002";
/* real slowdowns lift every repeat */
const REPEATS = 5;

export type DeriveResult = { p95Ms: number; updates: number };

/* one read per delta, unthrottled: worst case */
function growThought(): number[] {
  const index = createActivityIndex();
  const samples: number[] = [];
  let text = "**Checking the build**\n\n";

  while (text.length < THOUGHT_BYTES) {
    text += DELTA;
    index.remember({
      block_id: `rsn:${RUN}:0`,
      ordinal: 3,
      command_id: null,
      run_id: RUN,
      kind: "reasoning",
      text,
    });

    const start = performance.now();

    index.read(RUN);
    samples.push(performance.now() - start);
  }

  return samples;
}

export function runDerive(): DeriveResult {
  growThought();

  const runs = Array.from({ length: REPEATS }, growThought);
  const p95s = runs.map((samples) => percentile(samples, 0.95));

  return { p95Ms: Math.min(...p95s), updates: runs[0]?.length ?? 0 };
}

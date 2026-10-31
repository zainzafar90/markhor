import { advanceChunk, veilBoost, veilStep, type VeilChunk } from "./stream-veil-math.ts";

/* matches the ::highlight(stream-veil-N) rules */
export const VEIL_STEPS = 8;

export type Bucket<R> = { add(range: R): unknown; delete(range: R): boolean };

export type LitChunk<R> = { chunk: VeilChunk; range: R | null; step: number };

/* touches highlights only on range or step change */
function relight<R>(
  lit: LitChunk<R>,
  chunk: VeilChunk,
  range: R | null,
  buckets: readonly Bucket<R>[],
): LitChunk<R> {
  const step = veilStep(chunk.progress, VEIL_STEPS);

  if (lit.range !== range || lit.step !== step) {
    if (lit.range !== null) {
      buckets[lit.step]?.delete(lit.range);
    }

    if (range !== null) {
      buckets[step]?.add(range);
    }
  }

  return { chunk, range, step };
}

function unlight<R>(lit: LitChunk<R>, buckets: readonly Bucket<R>[]): void {
  if (lit.range !== null) {
    buckets[lit.step]?.delete(lit.range);
  }
}

/* one frame: advance, re-bucket, drop the finished */
export function advanceLit<R>(
  lit: readonly LitChunk<R>[],
  now: number,
  buckets: readonly Bucket<R>[],
): LitChunk<R>[] {
  const boost = veilBoost(lit.length);
  const next: LitChunk<R>[] = [];

  for (const entry of lit) {
    const chunk = advanceChunk(entry.chunk, now, boost);

    if (chunk.progress >= 1) {
      unlight(entry, buckets);
    } else {
      next.push(relight(entry, chunk, entry.range, buckets));
    }
  }

  return next;
}

/* rebinds ranges reaching text from `from` on */
export function relitAfterChange<R>(
  lit: readonly LitChunk<R>[],
  chunks: readonly VeilChunk[],
  from: number,
  rangeFor: (chunk: VeilChunk) => R | null,
  buckets: readonly Bucket<R>[],
): LitChunk<R>[] {
  const byStart = new Map(lit.map((entry) => [entry.chunk.start, entry]));
  const next = chunks.map((chunk) => {
    const entry = byStart.get(chunk.start) ?? { chunk, range: null, step: 0 };

    byStart.delete(chunk.start);

    if (entry.range !== null && entry.chunk.end === chunk.end && chunk.end < from) {
      return entry;
    }

    return relight(entry, chunk, rangeFor(chunk), buckets);
  });

  byStart.forEach((entry) => unlight(entry, buckets));
  return next;
}

export function clearLit<R>(lit: readonly LitChunk<R>[], buckets: readonly Bucket<R>[]): void {
  lit.forEach((entry) => unlight(entry, buckets));
}

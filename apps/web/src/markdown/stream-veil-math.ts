/* constants match Zeron's veil crate */
export const VEIL_EMA_SEED_MS = 160;

const MIN_FADE_MS = 120;

const MAX_FADE_MS = 400;

const GAP_CLAMP_MS = 1_000;

const CURVE_POW = 1.6;

export type VeilChunk = { start: number; end: number; durationMs: number; progress: number };

export function veilDurationMs(emaMs: number): number {
  return Math.min(MAX_FADE_MS, Math.max(MIN_FADE_MS, emaMs * 3));
}

export function nextEmaMs(emaMs: number, gapMs: number): number {
  return emaMs * 0.7 + Math.min(gapMs, GAP_CLAMP_MS) * 0.3;
}

/* text alpha at fade progress 0..1 */
export function veilOpacity(progress: number): number {
  const clamped = Math.min(1, Math.max(0, progress));

  return 1 - (1 - clamped) ** CURVE_POW;
}

/* a backed-up stream fades faster */
export function veilBoost(activeChunks: number): number {
  return 1 + 0.3 * Math.max(0, activeChunks - 2);
}

export function commonPrefix(before: string, after: string): number {
  if (after.startsWith(before)) {
    return before.length;
  }

  let at = 0;

  while (at < before.length && at < after.length && before[at] === after[at]) {
    at += 1;
  }

  return at;
}

/* rewrites keep fades on the shared prefix; the new tail fades */
export function chunksAfterChange(
  chunks: readonly VeilChunk[],
  before: string,
  after: string,
  durationMs: number,
): VeilChunk[] {
  const kept = commonPrefix(before, after);
  const clipped = chunks
    .map((chunk) => ({ ...chunk, end: Math.min(chunk.end, kept) }))
    .filter((chunk) => chunk.start < chunk.end);

  if (after.length <= kept) {
    return clipped;
  }

  return [...clipped, { start: kept, end: after.length, durationMs, progress: 0 }];
}

/* advances every chunk; drops the finished */
export function stepChunks(chunks: readonly VeilChunk[], elapsedMs: number): VeilChunk[] {
  const boost = veilBoost(chunks.length);

  return chunks
    .map((chunk) => ({
      ...chunk,
      progress: chunk.progress + (elapsedMs * boost) / chunk.durationMs,
    }))
    .filter((chunk) => chunk.progress < 1);
}

/* which of `steps` alpha buckets a chunk paints in */
export function veilStep(progress: number, steps: number): number {
  return Math.min(steps - 1, Math.floor(veilOpacity(progress) * steps));
}

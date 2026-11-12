export const VEIL_EMA_SEED_MS = 160;

const MIN_FADE_MS = 120;

const MAX_FADE_MS = 400;

const GAP_CLAMP_MS = 1_000;

const CURVE_POW = 1.6;

/* every repaint redraws the veiled text */
const STEP_GAP_MS = 30;

export type VeilChunk = {
  start: number;
  end: number;
  durationMs: number;
  progress: number;
  /* when progress was last advanced */
  at: number;
};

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

/* rewrites keep prefix fades; new tail fades */
export function chunksAfterChange(
  chunks: readonly VeilChunk[],
  kept: number,
  length: number,
  durationMs: number,
  now: number,
): VeilChunk[] {
  const clipped = chunks
    .map((chunk) => (chunk.end <= kept ? chunk : { ...chunk, end: kept }))
    .filter((chunk) => chunk.start < chunk.end);

  if (length <= kept) {
    return clipped;
  }

  return [...clipped, { start: kept, end: length, durationMs, progress: 0, at: now }];
}

/* each chunk counts from its own last step */
export function advanceChunk(chunk: VeilChunk, now: number, boost: number): VeilChunk {
  const elapsed = Math.max(0, now - chunk.at);

  return { ...chunk, progress: chunk.progress + (elapsed * boost) / chunk.durationMs, at: now };
}

export function veilStep(progress: number, steps: number): number {
  return Math.min(steps - 1, Math.floor(veilOpacity(progress) * steps));
}

export function veilFrameDue(now: number, lastStep: number | null): boolean {
  return lastStep === null || now - lastStep >= STEP_GAP_MS;
}

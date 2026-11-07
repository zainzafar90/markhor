import type { HitRange } from "./file-viewer-lines.ts";

/* below this, chunks keep native find and copy */
export const VIRTUAL_LINE_THRESHOLD = 20_000;

export const FALLBACK_LINE_HEIGHT = 19;

export function shouldVirtualise(total: number): boolean {
  return total > VIRTUAL_LINE_THRESHOLD;
}

export function hitScrollIndex(range: HitRange, total: number): number {
  const middle = Math.floor((range.first + range.last) / 2);

  return Math.min(Math.max(middle, 0), Math.max(total - 1, 0));
}

export function parseLineHeight(computed: string): number {
  const pixels = computed.endsWith("px") ? Number.parseFloat(computed) : Number.NaN;

  return Number.isFinite(pixels) && pixels > 0 ? pixels : FALLBACK_LINE_HEIGHT;
}

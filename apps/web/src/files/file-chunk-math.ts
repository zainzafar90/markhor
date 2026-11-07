import type { HitRange } from "./file-viewer-lines.ts";

export const CHUNK_LINES = 100;

export type Segment = { from: number; to: number; hit: boolean };

export function chunkCount(total: number): number {
  return Math.ceil(total / CHUNK_LINES);
}

export function chunkSegments(chunk: number, total: number, range: HitRange | null): Segment[] {
  const from = chunk * CHUNK_LINES;
  const to = Math.min(from + CHUNK_LINES, total);
  const hitFrom = range === null ? to : Math.max(range.first, from);
  const hitTo = range === null ? from : Math.min(range.last + 1, to);

  if (hitFrom >= hitTo) {
    return [{ from, to, hit: false }];
  }

  return [
    { from, to: hitFrom, hit: false },
    { from: hitFrom, to: hitTo, hit: true },
    { from: hitTo, to, hit: false },
  ].filter((each) => each.to > each.from);
}

export function chunkHasHit(chunk: number, range: HitRange | null): boolean {
  return (
    range !== null && range.first < (chunk + 1) * CHUNK_LINES && range.last >= chunk * CHUNK_LINES
  );
}

import type { PaintStamp } from "./page-probe-types.ts";

/* stringified into the page; stay self-contained */
export function alignedKeyMs(worked: number, stamp: PaintStamp, doneAt?: number): number {
  /* frame time before the key's work is not the key's */
  return worked + stamp.end - Math.max(stamp.frameStart, doneAt ?? stamp.frameStart);
}

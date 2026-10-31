import type { TurnPreview } from "../contract/conversation/timeline-contract.ts";

/* newest or unanswered turns may still change */
export function previewStaleMs(latest: boolean, data: TurnPreview | undefined): number {
  return latest || data?.reply === null ? 0 : Infinity;
}

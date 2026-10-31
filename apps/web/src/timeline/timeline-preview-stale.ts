import type { TurnPreview } from "../contract/conversation/timeline-contract.ts";

/* the newest turn or an unanswered one may still change */
export function previewStaleMs(latest: boolean, data: TurnPreview | undefined): number {
  return latest || data?.reply === null ? 0 : Infinity;
}

import type { PreviewSlot } from "../contract/workspace/preview-contract.ts";
import { sameSlot } from "./preview-slot-reuse.ts";

type Shown = { kind: string } & Partial<{ slot: PreviewSlot; shown: number }>;

export function goneSlot(
  listed: PreviewSlot[] | undefined,
  updatedAt: number,
  view: Shown,
): PreviewSlot | null {
  if (view.kind !== "open" || listed === undefined || !view.slot || view.shown === undefined) {
    return null;
  }

  /* a scan from before this open is stale */
  if (updatedAt <= view.shown) {
    return null;
  }

  const shown = view.slot;
  const live = listed.find((each) => sameSlot(each, shown));

  if (live?.state === "stopped") {
    return live;
  }

  return live === undefined ? shown : null;
}

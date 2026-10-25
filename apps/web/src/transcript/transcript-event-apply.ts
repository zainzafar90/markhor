import type { ZenroEvent } from "../contract/event-contract.ts";
import type { RunTracker } from "./transcript-active-run.ts";
import type { BlockIndex } from "./transcript-blocks.ts";
import { foldEvent } from "./transcript-fold.ts";

export function applyTranscriptEvent(
  event: ZenroEvent,
  blocks: BlockIndex,
  runs: RunTracker,
): void {
  const changed = foldEvent(event, { get: blocks.get, nextOrdinal: blocks.nextOrdinal });

  runs.trackEvent(event, changed);
  blocks.upsert(changed);
}

import type { ZenroEvent } from "../contract/event-contract.ts";
import type { RunTracker } from "./transcript-active-run.ts";
import type { BlockIndex } from "./transcript-blocks.ts";
import { foldEvent } from "./transcript-fold.ts";
import type { TranscriptPhase, TranscriptWindow } from "./transcript-phase.ts";

function isRewind(event: ZenroEvent): boolean {
  return event.type === "conversation.rewound" || event.type === "conversation.rewind_undone";
}

export function canFold(
  phase: TranscriptPhase,
  view: TranscriptWindow,
  event: ZenroEvent,
): boolean {
  return phase.kind === "ready" && (view === "latest" || isRewind(event));
}

export function applyTranscriptEvent(
  event: ZenroEvent,
  blocks: BlockIndex,
  runs: RunTracker,
): void {
  const changed = foldEvent(event, blocks);

  runs.trackEvent(event, changed);
  blocks.upsert(changed);

  if (changed.length === 0 && isRewind(event)) {
    blocks.notifyRewound();
  }
}

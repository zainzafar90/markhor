import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import type { RunTracker } from "../run/transcript-active-run.ts";
import type { BlockIndex } from "./transcript-blocks.ts";
import { foldEvent } from "../fold/transcript-fold.ts";
import type { TranscriptPhase, TranscriptWindow } from "../run/transcript-phase.ts";

function isRewind(event: MarkhorEvent): boolean {
  return event.type === "conversation.rewound" || event.type === "conversation.rewind_undone";
}

export function canFold(
  phase: TranscriptPhase,
  view: TranscriptWindow,
  event: MarkhorEvent,
): boolean {
  return phase.kind === "ready" && (view === "latest" || isRewind(event));
}

export function applyTranscriptEvent(
  event: MarkhorEvent,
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

import type { TranscriptPhase } from "../../transcript/run/transcript-phase.ts";
import type { OutboxEntry } from "../../send/send-entry.ts";

/* only the ready latest window is complete */
export function isLatestReady(phase: TranscriptPhase): boolean {
  return phase.kind === "ready" && phase.window === "latest";
}

/* one reply per box, none while the send is held */
export function repliesLocked(tapped: string | null, blockId: string, blocked: boolean): boolean {
  return blocked || tapped === blockId;
}

/* a local send not yet in the transcript hides the box */
export function hasLocalSend(entries: readonly OutboxEntry[], conversationId: string): boolean {
  return entries.some(
    (entry) => entry.kind === "pending" && entry.conversationId === conversationId,
  );
}

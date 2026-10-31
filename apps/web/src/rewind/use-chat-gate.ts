import { useOfflineReason } from "../connection/use-offline-reason.ts";
import { useTranscriptPhase } from "../transcript/view/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";

/* why rewind and fork are off right now, or null */
export function useChatGate(store: TranscriptStore, runActive: boolean): string | null {
  const offline = useOfflineReason();
  const phase = useTranscriptPhase(store);

  if (offline !== null) {
    return offline;
  }

  if (runActive) {
    return "Stop the run first";
  }

  return phase.kind === "ready" && phase.window === "history"
    ? "Jump to the latest messages first"
    : null;
}

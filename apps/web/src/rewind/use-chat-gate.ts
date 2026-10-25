import { useSyncSnapshot } from "../app/app-context.tsx";
import { useTranscriptPhase } from "../transcript/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";

/* why rewind and fork are off right now, or null */
export function useChatGate(store: TranscriptStore, runActive: boolean): string | null {
  const { connection } = useSyncSnapshot();
  const phase = useTranscriptPhase(store);

  if (connection !== "connected") {
    return "Not connected";
  }

  if (runActive) {
    return "Stop the run first";
  }

  return phase.kind === "ready" && phase.window === "history"
    ? "Jump to the latest messages first"
    : null;
}

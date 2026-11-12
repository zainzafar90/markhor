import { useSyncSnapshot } from "../../app/app-context.tsx";
import type { TranscriptStore } from "../../transcript/store/transcript-store.ts";
import { useTranscriptPhase } from "../../transcript/view/transcript-hooks.ts";
import { sendTarget } from "./send-route.ts";

export type SendGate = { open: boolean; reason: string | null };

export function useSendGate(store: TranscriptStore, hasContent: boolean): SendGate {
  const { environment } = useSyncSnapshot();
  /* environmentId changes only with the phase */
  useTranscriptPhase(store);
  const target = sendTarget(environment?.environment_id ?? null, store.environmentId());

  if (target.kind === "ok") {
    return { open: true, reason: null };
  }

  return { open: false, reason: hasContent ? target.message : null };
}

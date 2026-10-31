import { useOutboxEntries } from "../app/app-context.tsx";
import { isVisibleSend } from "../send/send-entry.ts";
import {
  useActiveRunId,
  useBlockOrder,
  useTranscriptPhase,
} from "../transcript/view/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";

/* loaded, empty and nothing sent: the chat has not started */
export function useFreshChat(store: TranscriptStore): boolean {
  const order = useBlockOrder(store);
  const phase = useTranscriptPhase(store);
  const activeRunId = useActiveRunId(store);
  const sending = useOutboxEntries().some(
    (entry) => isVisibleSend(entry) && entry.conversationId === store.conversationId,
  );

  return phase.kind === "ready" && order.length === 0 && activeRunId === null && !sending;
}

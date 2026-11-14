import { useSyncExternalStore } from "react";

import { useOutboxEntries } from "../../app/app-context.tsx";
import { isVisibleSend } from "../../send/send-entry.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { waitingKind, type WaitingKind } from "./waiting-phase.ts";
import { runOf, turnProgress } from "./waiting-turn.ts";

function landedKind(store: TranscriptStore): WaitingKind {
  const prompt = store.blocks.newestPrompt();

  if (prompt === null || (prompt.status !== "dispatching" && prompt.status !== "running")) {
    return "none";
  }

  const progress = turnProgress(store.blocks, prompt);

  return waitingKind(prompt.status, runOf(store.activeRunId(), progress), progress.hasOutput);
}

/* the one waiting row: unconfirmed sends first, then the landed turn */
export function useWaitingKind(store: TranscriptStore): WaitingKind {
  const landed = useSyncExternalStore(store.blocks.subscribeAny, () => landedKind(store));
  const sending = useOutboxEntries().some(
    (entry) =>
      isVisibleSend(entry) &&
      entry.conversationId === store.conversationId &&
      entry.state.kind === "sending",
  );

  return sending ? waitingKind("sending", "pending", false) : landed;
}

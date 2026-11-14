import { useSyncExternalStore } from "react";

import { useOutboxEntries } from "../../app/app-context.tsx";
import { isVisibleSend } from "../../send/send-entry.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { newestTurnBlock } from "./newest-turn-block.ts";
import { waitingKind, type WaitingKind, type WaitingRun } from "./waiting-phase.ts";

function runState(store: TranscriptStore, promptOrdinal: number): WaitingRun {
  const newest = newestTurnBlock(store.blocks);

  if (newest?.kind === "run_status" && newest.ordinal > promptOrdinal) {
    return "ended";
  }

  return store.activeRunId() === null ? "pending" : "started";
}

function landedKind(store: TranscriptStore): WaitingKind {
  const prompt = store.blocks.newestPrompt();

  if (prompt === null) {
    return "none";
  }

  return waitingKind(prompt.status, runState(store, prompt.ordinal));
}

/* unconfirmed sends first, then landed turn */
export function useWaitingKind(store: TranscriptStore): WaitingKind {
  const landed = useSyncExternalStore(store.blocks.subscribeAny, () => landedKind(store));
  const sending = useOutboxEntries().some(
    (entry) =>
      isVisibleSend(entry) &&
      entry.conversationId === store.conversationId &&
      entry.state.kind === "sending",
  );

  return sending ? waitingKind("sending", "pending") : landed;
}

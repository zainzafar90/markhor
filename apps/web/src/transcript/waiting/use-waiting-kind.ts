import { useSyncExternalStore } from "react";

import type { Block } from "../../contract/run/block-contract.ts";
import { useOutboxEntries } from "../../app/app-context.tsx";
import { userBlockId } from "../../contract/run/block-ids.ts";
import { isVisibleSend, type OutboxEntry, type PendingSend } from "../../send/send-entry.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { newestTurnBlock } from "./newest-turn-block.ts";
import { waitingKind, type WaitingKind, type WaitingRun } from "./waiting-phase.ts";

type Prompt = Extract<Block, { kind: "user_text" }>;

function newestUserOf(store: TranscriptStore): Prompt | null {
  const order = store.blocks.order();

  for (let index = order.length - 1; index >= 0; index -= 1) {
    const block = store.blocks.get(order[index] ?? "");

    if (block?.kind === "user_text" && block.rewound === undefined) {
      return block;
    }
  }

  return null;
}

/* a failed run pauses the queue; a finished one drains it */
function runState(store: TranscriptStore, promptOrdinal: number): WaitingRun {
  const newest = newestTurnBlock(store.blocks);

  if (newest?.kind === "run_status" && newest.ordinal > promptOrdinal) {
    return "ended";
  }

  return store.activeRunId() === null ? "pending" : "started";
}

function landedKind(store: TranscriptStore): WaitingKind {
  const prompt = newestUserOf(store);

  if (prompt === null) {
    return "none";
  }

  const run = runState(store, prompt.ordinal);

  return waitingKind(prompt.status, run);
}

function unlandedSends(store: TranscriptStore, entries: readonly OutboxEntry[]): string[] {
  return entries
    .filter(
      (entry): entry is PendingSend =>
        isVisibleSend(entry) &&
        entry.conversationId === store.conversationId &&
        (entry.state.kind === "sending" || entry.state.kind === "accepted"),
    )
    .map((entry) => userBlockId(entry.command.command_id));
}

/* unconfirmed sends first, then landed turn */
export function useWaitingKind(store: TranscriptStore): WaitingKind {
  const ids = unlandedSends(store, useOutboxEntries());

  return useSyncExternalStore(store.blocks.subscribeAny, () =>
    ids.some((id) => store.blocks.get(id) === undefined)
      ? waitingKind("sending", "pending")
      : landedKind(store),
  );
}

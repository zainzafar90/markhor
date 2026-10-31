import type { RewindState } from "../contract/transfer/rewind-reply-contract.ts";
import type { MockJournal } from "./mock-journal.ts";

export type MockRewind = {
  id: string;
  chat: string;
  fromOrdinal: number;
  turns: number;
  filesRestored: number;
  text: string;
  atSeq: number;
  undone: boolean;
};

/* a started turn since seals the undo, like the server */
export function sealed(journal: MockJournal, rewind: MockRewind): boolean {
  return journal.events.some(
    (event) =>
      event.seq > rewind.atSeq &&
      event.type === "run.started" &&
      event.conversation_id === rewind.chat,
  );
}

export function stateOf(rewind: MockRewind, undoable: boolean): RewindState {
  return {
    rewind_id: rewind.id,
    from_ordinal: rewind.fromOrdinal,
    turns: rewind.turns,
    files_restored: rewind.filesRestored,
    undoable,
  };
}

export function replyOf(journal: MockJournal, made: MockRewind, replayed: boolean) {
  return {
    environment_id: journal.environmentId,
    replayed,
    state: stateOf(made, !sealed(journal, made) && !made.undone),
    text: made.text,
  };
}

export function rewoundEvent(made: MockRewind, runId: string) {
  return {
    type: "conversation.rewound" as const,
    data: {
      rewind_id: made.id,
      drops_run: runId,
      from_ordinal: made.fromOrdinal,
      turns: made.turns,
      restore_id: made.filesRestored > 0 ? made.id : null,
      files_restored: made.filesRestored,
      cut: null,
    },
  };
}

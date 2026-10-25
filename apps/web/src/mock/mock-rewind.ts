import { uuidV7 } from "../api/uuid-v7.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import type { RewindState } from "../contract/rewind-contract.ts";
import type { RewindApi } from "../rewind/rewind-api.ts";
import { emit, type MockConversation, type MockJournal } from "./mock-journal.ts";
import { mockFork } from "./mock-fork.ts";
import { mockRewindPreview } from "./mock-rewind-preview.ts";
import { newestUserOrdinal, shownTurn, turnsFrom } from "./mock-rewind-turns.ts";
import { ok, rejection } from "./mock-reply.ts";

type Run = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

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

const REWINDS = new WeakMap<MockJournal, MockRewind[]>();

function rewindsOf(journal: MockJournal): MockRewind[] {
  const known = REWINDS.get(journal) ?? [];

  REWINDS.set(journal, known);

  return known;
}

/* a started turn since seals the undo, like the server */
function sealed(journal: MockJournal, rewind: MockRewind): boolean {
  return journal.events.some(
    (event) =>
      event.seq > rewind.atSeq &&
      event.type === "run.started" &&
      event.conversation_id === rewind.chat,
  );
}

function stateOf(rewind: MockRewind, undoable: boolean): RewindState {
  return {
    rewind_id: rewind.id,
    from_ordinal: rewind.fromOrdinal,
    turns: rewind.turns,
    files_restored: rewind.filesRestored,
    undoable,
  };
}

export function mockRewindApi(journal: MockJournal, read: Run, write: Run): RewindApi {
  const chatOf = (id: string): MockConversation | undefined => journal.conversations.get(id);

  return {
    ...mockRewindPreview(journal, read),
    ...mockFork(journal, write),
    rewind: (chatId, body) =>
      write(() => {
        const chat = chatOf(chatId);
        const earlier = rewindsOf(journal).find((each) => each.id === body.command_id);

        if (!chat) {
          return rejection(journal, "not_found", "conversation not found");
        }

        if (earlier) {
          return ok(200, replyOf(journal, earlier, true));
        }

        const turn = shownTurn(chat, body.block_id);

        if (chat.activeRun !== null) {
          return rejection(journal, "run_active", "Stop the run first");
        }

        if (!turn) {
          return rejection(
            journal,
            "not_found",
            "that message is not a turn that can be rewound to",
          );
        }

        if (body.expected !== newestUserOrdinal(chat)) {
          return rejection(
            journal,
            "rewind_stale",
            "This chat changed. Select a message to rewind again.",
          );
        }

        if (chat.harness === "pi") {
          return rejection(journal, "unsupported", "pi cannot rewind a chat yet");
        }

        const made: MockRewind = {
          id: body.command_id,
          chat: chatId,
          fromOrdinal: turn.ordinal,
          turns: turnsFrom(chat, turn.ordinal),
          filesRestored: body.files?.length ?? 0,
          text: turn.text,
          atSeq: journal.seq,
          undone: false,
        };

        rewindsOf(journal).push(made);
        const runId = journal.commands.get(turn.command_id ?? "")?.runId ?? uuidV7();

        emit(journal, chat, { runId: null, commandId: null }, rewoundEvent(made, runId));

        return ok(200, replyOf(journal, made, false));
      }),
    getRewindState: (chatId) =>
      read(() => {
        const latest = rewindsOf(journal).findLast((each) => each.chat === chatId && !each.undone);
        const live = latest !== undefined && !sealed(journal, latest);

        return ok(200, {
          environment_id: journal.environmentId,
          rewind: live ? stateOf(latest, true) : null,
        });
      }),
    undoRewind: (chatId, rewindId) =>
      write(() => {
        const chat = chatOf(chatId);
        const made = rewindsOf(journal).find(
          (each) => each.id === rewindId && each.chat === chatId,
        );

        if (!chat || !made) {
          return rejection(journal, "not_found", "no such rewind in this chat");
        }

        const undone = (replayed: boolean) =>
          ok(200, {
            environment_id: journal.environmentId,
            replayed,
            rewind_id: rewindId,
            files_restored: made.filesRestored,
          });

        if (made.undone) {
          return undone(true);
        }

        if (sealed(journal, made)) {
          return rejection(
            journal,
            "rewind_stale",
            "A message was sent since, so this can't be undone",
          );
        }

        made.undone = true;
        emit(
          journal,
          chat,
          { runId: null, commandId: null },
          { type: "conversation.rewind_undone", data: { rewind_id: rewindId } },
        );

        return undone(false);
      }),
    restoreFiles: (_chat, body) =>
      write(() =>
        ok(200, {
          environment_id: journal.environmentId,
          restore_id: body.request_id,
          restored: body.paths.length,
        }),
      ),
  };
}

function replyOf(journal: MockJournal, made: MockRewind, replayed: boolean) {
  return {
    environment_id: journal.environmentId,
    replayed,
    state: stateOf(made, !sealed(journal, made) && !made.undone),
    text: made.text,
  };
}

function rewoundEvent(made: MockRewind, runId: string) {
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

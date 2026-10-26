import type { ApiResult } from "../api/zenro-api.ts";
import type { RestoreFile } from "../contract/checkpoint-contract.ts";
import type { FilesChoice, RewindPreview } from "../contract/rewind-contract.ts";
import type { RewindApi } from "../rewind/rewind-api.ts";
import type { MockConversation, MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";
import { shownTurn, turnsFrom } from "./mock-rewind-turns.ts";

type Run = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

const DEMO_FILES: readonly RestoreFile[] = [
  { path: "src/lib.rs", identity: "demo-lib", action: "write", state: "clean" },
  { path: "src/new-module.rs", identity: "demo-module", action: "delete", state: "clean" },
  { path: "README.md", identity: "demo-readme", action: "write", state: "changed_since" },
  { path: "docs/old-notes.md", identity: "demo-gone", action: "write", state: "unavailable" },
];

/* a project chat has saved files, except its newest turn, which changed none */
function filesOf(chat: MockConversation, turns: number): FilesChoice {
  if (chat.projectId === null) {
    return { state: "unavailable", reason: "This chat isn't in a project" };
  }

  if (turns === 1) {
    return { state: "available", files: [], skipped: [] };
  }

  return { state: "available", files: [...DEMO_FILES], skipped: ["target/huge.bin"] };
}

function chatChoiceOf(chat: MockConversation): RewindPreview["chat"] {
  return chat.harness === "pi"
    ? { state: "unavailable", reason: "pi cannot rewind a chat yet" }
    : { state: "available" };
}

export function mockRewindPreview(
  journal: MockJournal,
  read: Run,
): Pick<RewindApi, "previewRewind"> {
  return {
    previewRewind: (chatId, blockId) =>
      read(() => {
        const chat = journal.conversations.get(chatId);

        if (!chat) {
          return rejection(journal, "not_found", "conversation not found");
        }

        const turn = shownTurn(chat, blockId);
        const runId = journal.commands.get(turn?.command_id ?? "")?.runId;

        if (!turn || runId === null || runId === undefined) {
          return rejection(
            journal,
            "not_found",
            "that message is not a turn that can be rewound to",
          );
        }

        const turns = turnsFrom(chat, turn.ordinal);

        return ok(200, {
          environment_id: journal.environmentId,
          run_id: runId,
          ordinal: turn.ordinal,
          turns,
          chat: chatChoiceOf(chat),
          files: filesOf(chat, turns),
        });
      }),
  };
}

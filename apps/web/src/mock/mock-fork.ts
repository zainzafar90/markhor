import type { ApiResult } from "../api/zenro-api.ts";
import type { Block } from "../contract/block-contract.ts";
import type { RewindApi } from "../rewind/rewind-api.ts";
import { emit, type MockConversation, type MockJournal } from "./mock-journal.ts";
import { createMockConversation } from "./mock-conversation-create.ts";
import { upsertBlocks } from "./mock-block-order.ts";
import { ok, rejection } from "./mock-reply.ts";
import { shownTurn } from "./mock-rewind-turns.ts";

type Run = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

const COPIED: ReadonlySet<Block["kind"]> = new Set([
  "user_text",
  "assistant_text",
  "reasoning",
  "tool",
  "notice",
  "run_status",
]);

/* read-only copies: no command, run or blob links back */
function copies(source: MockConversation, copy: string, upTo: number): Block[] {
  return source.blocks
    .filter((block) => block.ordinal <= upTo && block.rewound === undefined)
    .filter(
      (block) =>
        COPIED.has(block.kind) && !(block.kind === "user_text" && block.status === "queued"),
    )
    .map((block, index) => ({
      ...block,
      block_id: `fk:${copy}:${index + 1}`,
      ordinal: index + 1,
      command_id: null,
      run_id: null,
    }));
}

export function mockFork(journal: MockJournal, write: Run): Pick<RewindApi, "forkChat"> {
  return {
    forkChat: (chatId, body) =>
      write(() => {
        const source = journal.conversations.get(chatId);
        const turn = source && shownTurn(source, body.block_id);

        if (!source || !turn) {
          return rejection(journal, "not_found", "that message is not a turn to fork from");
        }

        if (source.activeRun !== null) {
          return rejection(journal, "run_active", "Stop the run first");
        }

        if (source.harness === "pi") {
          return rejection(journal, "unsupported", "pi cannot fork a chat yet");
        }

        const next = source.blocks.find(
          (block) => block.kind === "user_text" && block.ordinal > turn.ordinal && !block.rewound,
        );
        const upTo = next ? next.ordinal - 1 : (source.blocks.at(-1)?.ordinal ?? 0);
        const made = createMockConversation(journal, {
          conversation_id: body.conversation_id,
          title: `${source.title} (fork)`,
          cwd: null,
          harness: source.harness,
          project_id: source.projectId,
          mode: null,
          subagents: source.subagents,
        });

        if (made.kind !== "ok") {
          return made;
        }

        const chat = journal.conversations.get(body.conversation_id);

        if (!chat) {
          return rejection(journal, "not_found", "the fork was not stored");
        }

        const history = copies(source, chat.id, upTo);

        upsertBlocks(chat, [
          ...history,
          {
            block_id: `seam:${chat.id}`,
            ordinal: history.length + 1,
            command_id: null,
            run_id: null,
            kind: "fork_seam",
            source_conversation_id: source.id,
            source_title: source.title,
          },
        ]);
        emit(
          journal,
          chat,
          { runId: null, commandId: null },
          {
            type: "conversation.forked",
            data: {
              source_conversation_id: source.id,
              source_title: source.title,
              source_run_id: journal.commands.get(turn.command_id ?? "")?.runId ?? source.id,
              up_to_ordinal: upTo,
              copied: history.length,
              truncated: false,
              cut: null,
            },
          },
        );

        return ok(201, {
          environment_id: journal.environmentId,
          replayed: false,
          created: made.value,
          source_conversation_id: source.id,
          copied: history.length,
          truncated: false,
        });
      }),
  };
}

import type { ApiResult } from "../api/zenro-api.ts";
import type { BookmarkEntry } from "../contract/bookmark-contract.ts";
import type { BookmarkApi } from "../timeline/bookmark-api.ts";
import { emit, nowIso, type MockConversation, type MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";

type Run = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

const LIST_LIMIT = 200;

/* when each message was bookmarked; the server keeps it in a table */
const MARKED_AT = new WeakMap<MockJournal, Map<string, string>>();

function markedAt(journal: MockJournal): Map<string, string> {
  const known = MARKED_AT.get(journal) ?? new Map<string, string>();

  MARKED_AT.set(journal, known);

  return known;
}

function oneLine(text: string): string {
  const line = text.split(/\s+/).filter(Boolean).join(" ");

  return line.length <= 160 ? line : `${line.slice(0, 159).trimEnd()}…`;
}

function userMessage(conversation: MockConversation, blockId: string) {
  const position = conversation.positions.get(blockId);
  const block = position === undefined ? undefined : conversation.blocks[position];

  return block?.kind === "user_text" ? block : undefined;
}

function entries(journal: MockJournal, conversation: MockConversation): BookmarkEntry[] {
  const stamps = markedAt(journal);

  return conversation.blocks
    .flatMap((block) =>
      block.kind === "user_text" && block.bookmarked === true
        ? [
            {
              block_id: block.block_id,
              ordinal: block.ordinal,
              prompt: oneLine(block.text),
              bookmarked_at: stamps.get(block.block_id) ?? "",
            },
          ]
        : [],
    )
    .toSorted(
      (left, right) =>
        right.bookmarked_at.localeCompare(left.bookmarked_at) || right.ordinal - left.ordinal,
    )
    .slice(0, LIST_LIMIT);
}

export function mockBookmarkApi(journal: MockJournal, read: Run, write: Run): BookmarkApi {
  return {
    setBookmark: (conversationId, change) =>
      write(() => {
        const conversation = journal.conversations.get(conversationId);
        const message = conversation && userMessage(conversation, change.block_id);

        if (!conversation || !message) {
          return rejection(journal, "not_found", "message not found in this chat");
        }

        const replayed = (message.bookmarked === true) === change.bookmarked;

        if (!replayed) {
          /* a bookmark is not chat activity */
          const activity = conversation.lastActivityAt;

          markedAt(journal).set(change.block_id, nowIso());
          emit(
            journal,
            conversation,
            { runId: null, commandId: null },
            { type: "message.bookmarked", data: change },
          );
          conversation.lastActivityAt = activity;
        }

        return ok(200, {
          environment_id: journal.environmentId,
          replayed,
          conversation_id: conversationId,
          block_id: change.block_id,
          bookmarked: change.bookmarked,
        });
      }),
    listBookmarks: (conversationId) =>
      read(() => {
        const conversation = journal.conversations.get(conversationId);

        if (!conversation) {
          return rejection(journal, "not_found", "conversation not found");
        }

        return ok(200, {
          environment_id: journal.environmentId,
          bookmarks: entries(journal, conversation),
        });
      }),
  };
}

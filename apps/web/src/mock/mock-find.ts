import type { ApiResult } from "../api/zenro-api.ts";
import type { Block } from "../contract/block-contract.ts";
import type { TurnGroup } from "../contract/timeline-contract.ts";
import { searchableText } from "../find/find-local.ts";
import type { FindApi } from "../find/find-api.ts";
import { countMatches, findWords, MAX_FIND_CHARS, phrasePattern } from "../find/find-match.ts";
import type { MockConversation, MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";

type Run = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

const MAX_SLOTS = 400;

function oneLine(text: string, limit: number): string {
  const line = text.split(/\s+/).filter(Boolean).join(" ");

  return [...line].length <= limit
    ? line
    : `${[...line]
        .slice(0, limit - 1)
        .join("")
        .trimEnd()}…`;
}

function sorted(conversation: MockConversation): Block[] {
  return conversation.blocks.toSorted((left, right) => left.ordinal - right.ordinal);
}

type Turn = { ordinal: number; bookmarked: boolean };

function groups(turns: readonly Turn[], slots: number): TurnGroup[] {
  const size = Math.max(1, Math.ceil(turns.length / slots));
  const result: TurnGroup[] = [];

  for (let start = 0; start < turns.length; start += size) {
    const chunk = turns.slice(start, start + size);

    result.push({
      ordinal: chunk[0]?.ordinal ?? 0,
      turns: chunk.length,
      ...(chunk.some((turn) => turn.bookmarked) && { bookmarked: true }),
    });
  }

  return result;
}

export function mockFindApi(journal: MockJournal, read: Run): FindApi {
  const chat = (id: string): MockConversation | undefined => journal.conversations.get(id);

  return {
    findInChat: (conversationId, q) =>
      read(() => {
        const conversation = chat(conversationId);
        const text = q.trim();

        if (text === "" || [...text].length > MAX_FIND_CHARS) {
          return rejection(journal, "invalid", "q must be 1 to 200 characters");
        }

        if (!conversation) {
          return rejection(journal, "not_found", "conversation not found");
        }

        const pattern = phrasePattern(findWords(text));
        const blocks = sorted(conversation);
        const hits = blocks.flatMap((block) => {
          const body = searchableText(block);
          const count = body === null ? 0 : countMatches(body, pattern);

          return count > 0 ? [{ ordinal: block.ordinal, count }] : [];
        });

        return ok(200, {
          environment_id: journal.environmentId,
          query: text,
          ordinals: hits.map((hit) => hit.ordinal),
          counts: hits.map((hit) => hit.count),
          newest_ordinal: blocks.at(-1)?.ordinal ?? 0,
          truncated: false,
        });
      }),
    listTurns: (conversationId, slots) =>
      read(() => {
        const conversation = chat(conversationId);

        if (!Number.isInteger(slots) || slots < 1 || slots > MAX_SLOTS) {
          return rejection(journal, "invalid", "slots must be 1 to 400");
        }

        if (!conversation) {
          return rejection(journal, "not_found", "conversation not found");
        }

        const users = sorted(conversation).flatMap((block) =>
          block.kind === "user_text"
            ? [{ ordinal: block.ordinal, bookmarked: block.bookmarked === true }]
            : [],
        );

        return ok(200, {
          environment_id: journal.environmentId,
          turns: users.length,
          last_ordinal: users.at(-1)?.ordinal ?? 0,
          groups: groups(users, slots),
        });
      }),
    turnPreview: (conversationId, ordinal) =>
      read(() => {
        const conversation = chat(conversationId);

        if (!conversation) {
          return rejection(journal, "not_found", "conversation not found");
        }

        const blocks = sorted(conversation);
        const index = blocks.findIndex((block) => block.ordinal === ordinal);
        const prompt = blocks[index];

        if (prompt?.kind !== "user_text") {
          return rejection(journal, "not_found", "no user message at that ordinal");
        }

        const after = blocks.slice(index + 1);
        const end = after.findIndex((block) => block.kind === "user_text");
        const reply = (end < 0 ? after : after.slice(0, end)).find(
          (block) => block.kind === "assistant_text",
        );

        return ok(200, {
          environment_id: journal.environmentId,
          ordinal,
          prompt: oneLine(prompt.text, 160),
          reply: reply?.kind === "assistant_text" ? oneLine(reply.text, 200) : null,
        });
      }),
  };
}

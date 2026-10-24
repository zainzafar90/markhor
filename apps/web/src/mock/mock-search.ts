import type { Block } from "../contract/block-contract.ts";
import type { SearchHit, SearchResults } from "../contract/search-contract.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import type { MockConversation, MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";

const MAX_QUERY_CHARS = 200;
const MAX_LIMIT = 50;
const DEFAULT_LIMIT = 20;
const SNIPPET_CHARS = 200;
const CONTEXT_BEFORE = 60;

type Searchable = { hit: Omit<SearchHit, "snippet">; text: string };

function searchable(conversation: MockConversation, block: Block): Searchable | null {
  const base = { conversation_id: conversation.id, block_id: block.block_id };

  switch (block.kind) {
    case "user_text":
    case "assistant_text": {
      return { hit: { ...base, ordinal: block.ordinal, kind: block.kind }, text: block.text };
    }
    case "tool": {
      const text = `${block.input_preview}\n${block.output_preview}`;
      return { hit: { ...base, ordinal: block.ordinal, kind: "tool" }, text };
    }
    default: {
      return null;
    }
  }
}

/* plain text around the first matching word */
export function mockSnippet(text: string, firstMatch: number): string {
  const chars = [...text];
  const start = Math.max(0, Math.min(firstMatch - CONTEXT_BEFORE, chars.length - SNIPPET_CHARS));

  return chars.slice(start, start + SNIPPET_CHARS).join("");
}

function matchAt(text: string, words: readonly string[]): number | null {
  const lower = text.toLowerCase();
  const positions = words.map((word) => lower.indexOf(word));

  if (positions.some((position) => position < 0)) {
    return null;
  }

  return Array.from(lower.slice(0, Math.min(...positions))).length;
}

function newestFirst(conversations: readonly MockConversation[]): MockConversation[] {
  return conversations.toSorted((left, right) =>
    right.lastActivityAt.localeCompare(left.lastActivityAt),
  );
}

/* substring stand-in for the server's FTS5 */
export function searchMock(
  journal: MockJournal,
  q: string,
  conversationId: string | null,
  limit: number | null,
): ApiResult<SearchResults> {
  const text = q.trim();
  const max = limit ?? DEFAULT_LIMIT;

  if (text === "" || [...text].length > MAX_QUERY_CHARS) {
    return rejection(journal, "invalid", "q must be 1 to 200 characters");
  }

  if (!Number.isInteger(max) || max < 1 || max > MAX_LIMIT) {
    return rejection(journal, "invalid", "limit must be 1 to 50");
  }

  const scope = conversationId === null ? null : journal.conversations.get(conversationId);

  if (scope === undefined) {
    return rejection(journal, "not_found", "conversation not found");
  }

  const words = text.toLowerCase().split(/\s+/);
  const hits: SearchHit[] = [];

  for (const conversation of scope ? [scope] : newestFirst([...journal.conversations.values()])) {
    for (const block of conversation.blocks.toReversed()) {
      const entry = searchable(conversation, block);
      const first = entry === null ? null : matchAt(entry.text, words);

      if (entry !== null && first !== null) {
        hits.push({ ...entry.hit, snippet: mockSnippet(entry.text, first) });
      }

      if (hits.length === max) {
        return ok(200, { environment_id: journal.environmentId, query: text, hits });
      }
    }
  }

  return ok(200, { environment_id: journal.environmentId, query: text, hits });
}

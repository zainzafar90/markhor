import type {
  ConversationMarks,
  MarkChange,
  MarksReply,
} from "../contract/conversation/conversation-marks-contract.ts";
import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import { applyMark } from "../conversations/chat-marks.ts";
import { nowIso, type MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";

/* same set as the server's output index */
const OUTPUT_TYPES = new Set<MarkhorEvent["type"]>([
  "run.ended",
  "run.approval_requested",
  "run.question_asked",
  "run.dispatch_unknown",
]);

const UNMARKED: ConversationMarks = { seen_seq: 0, pinned: false, snooze: null };

const MARKS = new WeakMap<MockJournal, Map<string, ConversationMarks>>();

function marksOf(journal: MockJournal): Map<string, ConversationMarks> {
  const known = MARKS.get(journal) ?? new Map<string, ConversationMarks>();

  MARKS.set(journal, known);

  return known;
}

export function mockMarks(journal: MockJournal, id: string): ConversationMarks {
  return marksOf(journal).get(id) ?? UNMARKED;
}

/* one pass over the journal per listing */
export function mockOutputSeqs(journal: MockJournal): Map<string, number> {
  const seqs = new Map<string, number>();

  for (const event of journal.events) {
    if (event.conversation_id !== null && OUTPUT_TYPES.has(event.type)) {
      seqs.set(event.conversation_id, event.seq);
    }
  }

  return seqs;
}

/* journals without touching the chat's activity */
function emitMarked(journal: MockJournal, id: string, marks: ConversationMarks): void {
  journal.seq += 1;

  const event: MarkhorEvent = {
    environment_id: journal.environmentId,
    journal_generation: journal.generation,
    seq: journal.seq,
    conversation_id: id,
    run_id: null,
    command_id: null,
    at: nowIso(),
    type: "conversation.marked",
    data: marks,
  };

  journal.events.push(event);
  journal.listeners.forEach((listener) => listener(event));
}

function problem(journal: MockJournal, change: MarkChange): string | null {
  if (change.mark === "seen" && change.seq > journal.seq) {
    return "seen seq is past the journal head";
  }

  if (change.mark === "snooze" && change.until !== null) {
    const until = Date.parse(change.until);

    return Number.isFinite(until) && until > Date.now() ? null : "snooze time has passed";
  }

  return null;
}

export function markMockConversation(
  journal: MockJournal,
  id: string,
  change: MarkChange,
): ApiResult<MarksReply> {
  if (!journal.conversations.has(id)) {
    return rejection(journal, "not_found", "conversation not found");
  }

  const invalid = problem(journal, change);

  if (invalid !== null) {
    return rejection(journal, "invalid", invalid);
  }

  const current = mockMarks(journal, id);
  const marks = applyMark(current, change, mockOutputSeqs(journal).get(id) ?? 0);
  const replayed = JSON.stringify(marks) === JSON.stringify(current);

  if (!replayed) {
    marksOf(journal).set(id, marks);
    emitMarked(journal, id, marks);
  }

  return ok(200, { environment_id: journal.environmentId, replayed, conversation_id: id, marks });
}

import type { ApiResult } from "../api/api-result.ts";
import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type {
  ImportInfo,
  SessionImportedReply,
} from "../contract/transfer/session-import-contract.ts";
import type { ImportApi } from "../import/import-api.ts";
import { createMockConversation } from "./mock-conversation-create.ts";
import { demoMessages, demoSessions, type DemoSession } from "./mock-import-sessions.ts";
import { emit, type MockJournal } from "./mock-journal.ts";
import { ok, rejection, type Run } from "./mock-reply.ts";

const listedAt = new WeakMap<MockJournal, number>();

function sessionsOf(journal: MockJournal, harness: Harness): DemoSession[] {
  const now = listedAt.get(journal) ?? Date.now();

  listedAt.set(journal, now);

  return demoSessions(harness, now);
}

function importedEvents(journal: MockJournal) {
  return journal.events.filter(
    (event): event is Extract<MarkhorEvent, { type: "conversation.imported" }> =>
      event.type === "conversation.imported",
  );
}

function chatFor(journal: MockJournal, harness: Harness, id: string): string | null {
  const found = importedEvents(journal).find(
    (event) => event.data.harness === harness && event.data.native_session_id === id,
  );

  return found?.conversation_id ?? null;
}

function importOne(
  journal: MockJournal,
  projectId: string,
  body: Parameters<ImportApi["importSession"]>[1],
): ApiResult<SessionImportedReply> {
  const reply = (conversationId: string, fresh: boolean) =>
    ok(fresh ? 201 : 200, {
      environment_id: journal.environmentId,
      conversation_id: conversationId,
      already_imported: !fresh && conversationId !== body.conversation_id,
      replayed: !fresh && conversationId === body.conversation_id,
    });
  const earlier = chatFor(journal, body.harness, body.native_session_id);

  if (earlier !== null) {
    return reply(earlier, false);
  }

  const session = sessionsOf(journal, body.harness).find(
    (each) => each.row.native_session_id === body.native_session_id,
  );

  if (!session || session.total === 0) {
    return rejection(journal, "not_found", "no session with that id");
  }

  const created = createMockConversation(journal, {
    conversation_id: body.conversation_id,
    title: null,
    cwd: null,
    harness: body.harness,
    project_id: projectId,
    mode: null,
    subagents: null,
  });
  const conversation = journal.conversations.get(body.conversation_id);

  if (created.kind !== "ok" || !conversation) {
    return rejection(journal, "invalid", "the chat could not be created");
  }

  const messages = demoMessages(session.row.title, session.total);
  const ids = { runId: null, commandId: null };

  conversation.title = session.row.title;
  emit(journal, conversation, ids, {
    type: "conversation.imported",
    data: {
      harness: body.harness,
      native_session_id: body.native_session_id,
      source_path: `/mock/sessions/${body.native_session_id}.jsonl`,
      total: session.total,
      shown: messages.length,
    },
  });
  messages.forEach((message, index) =>
    emit(journal, conversation, ids, {
      type: "conversation.message_imported",
      data: { block_id: `imp:${conversation.id}:${index}`, ...message },
    }),
  );

  return reply(conversation.id, true);
}

function importInfo(journal: MockJournal, conversationId: string): ImportInfo | null {
  const event = importedEvents(journal).find((each) => each.conversation_id === conversationId);

  if (!event) {
    return null;
  }

  const row = sessionsOf(journal, event.data.harness).find(
    (each) => each.row.native_session_id === event.data.native_session_id,
  )?.row;

  return {
    harness: event.data.harness,
    native_session_id: event.data.native_session_id,
    shown: event.data.shown,
    skipped: event.data.total - event.data.shown,
    imported_at: event.at,
    terminal_active: row?.maybe_open ?? false,
  };
}

export function mockImportApi(journal: MockJournal, read: Run, write: Run): ImportApi {
  return {
    importCandidates: () =>
      read(() =>
        ok(200, {
          environment_id: journal.environmentId,
          host: "mock-mac",
          candidates: [],
          truncated: false,
        }),
      ),
    listSessions: (_projectId, harness) =>
      read(() =>
        ok(200, {
          environment_id: journal.environmentId,
          host: "mock-mac",
          harness,
          sessions: sessionsOf(journal, harness).map(({ row }) => ({
            ...row,
            conversation_id: chatFor(journal, harness, row.native_session_id),
          })),
          next_cursor: null,
          truncated: false,
        }),
      ),
    importSession: (projectId, body) => write(() => importOne(journal, projectId, body)),
    getImportStatus: (conversationId) =>
      read(() =>
        ok(200, {
          environment_id: journal.environmentId,
          conversation_id: conversationId,
          import: importInfo(journal, conversationId),
        }),
      ),
    getTodos: (conversationId) =>
      read(() => {
        const latest = journal.events.findLast(
          (event): event is Extract<MarkhorEvent, { type: "run.todos" }> =>
            event.type === "run.todos" && event.conversation_id === conversationId,
        );

        return ok(200, {
          environment_id: journal.environmentId,
          conversation_id: conversationId,
          seq: latest?.seq ?? 0,
          items: latest?.data.items ?? [],
          explanation: latest?.data.explanation ?? null,
        });
      }),
  };
}

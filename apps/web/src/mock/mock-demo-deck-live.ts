import { uuidV7 } from "../api/uuid-v7.ts";
import type { Harness } from "../contract/harness-contract.ts";
import type { TodoStatus } from "../contract/todo-contract.ts";
import type { MockApi } from "./mock-api.ts";
import { emit, type MockConversation } from "./mock-journal.ts";
import { seedConversation, type SeedTurn } from "./mock-seed.ts";

export const MINUTE_MS = 60_000;
const NO_RUN = { runId: null, commandId: null };

export type Place = { projectId: string; mode: "in_folder" | "worktree" };

export type Live = {
  title: string;
  harness: Harness | null;
  place: Place;
  reply: string;
};

function chatOf(api: MockApi, id: string): MockConversation {
  const chat = api.server.journal.conversations.get(id);

  if (!chat) {
    throw new Error("mock seed: deck demo chat is missing");
  }

  return chat;
}

export function seedLive(api: MockApi, live: Live): MockConversation {
  const turn: SeedTurn = { prompt: live.title, reply: live.reply };
  const id = seedConversation(api, live.title, [turn], live.harness, live.place);

  return chatOf(api, id);
}

/* a run that never ends, so the card keeps working */
export function runForever(chat: MockConversation): void {
  chat.activeRun = {
    runId: uuidV7(),
    startedAt: new Date().toISOString(),
    commandId: uuidV7(),
    stop: () => {
      chat.activeRun = null;
    },
    steer: () => undefined,
  };
}

export function plan(
  api: MockApi,
  chat: MockConversation,
  texts: readonly string[],
  done: number,
): void {
  const items = texts.map((text, index) => ({
    id: null,
    text,
    status: (index < done ? "completed" : "pending") as TodoStatus,
  }));

  emit(api.server.journal, chat, NO_RUN, { type: "run.todos", data: { items } });
}

export function ask(api: MockApi, chat: MockConversation, summary: string): void {
  const { journal } = api.server;
  const ids = { runId: uuidV7(), commandId: uuidV7() };
  const id = uuidV7();

  journal.approvals.set(id, {
    id,
    conversationId: chat.id,
    ...ids,
    status: "pending",
    onDecided: () => undefined,
  });
  emit(journal, chat, ids, {
    type: "run.approval_requested",
    data: { approval_id: id, tool_name: "Bash", summary },
  });
}

export function ended(api: MockApi, chat: MockConversation, status: "completed" | "failed"): void {
  const error = status === "failed" ? "2 of 48 tests failed" : null;

  emit(
    api.server.journal,
    chat,
    { runId: uuidV7(), commandId: uuidV7() },
    {
      type: "run.ended",
      data: { status, error },
    },
  );
}

export function stamp(chat: MockConversation, minutesAgo: number): void {
  chat.lastActivityAt = new Date(Date.now() - minutesAgo * MINUTE_MS).toISOString();
}

export function steps(count: number, prefix: string): string[] {
  return Array.from({ length: count }, (_, index) => `${prefix} ${index + 1}`);
}

export function lines(count: number, prefix: string): string[] {
  return Array.from({ length: count }, (_, index) => `  ${prefix} ${index + 1}`);
}

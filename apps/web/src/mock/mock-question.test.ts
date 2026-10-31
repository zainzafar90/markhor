import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../api/uuid-v7.ts";
import { createAppSession, type AppSession } from "../app/app-session.ts";
import type { Block } from "../contract/run/block-contract.ts";
import type { QuestionAnswerBody } from "../contract/run/question-contract.ts";
import { createConversation } from "../conversations/conversation-create.ts";
import { sendQuestionAnswer } from "../questions/question-answer.ts";
import { questionCardView } from "../questions/question-card-state.ts";
import { memoryStorage } from "../send/send-test-kit.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { createMockApi, type MockApi } from "./mock-api.ts";

const clock = {
  now: () => Date.now(),
  setTimeout: (run: () => void, ms: number) => setTimeout(run, ms / 100),
  clearTimeout: (handle: unknown) => clearTimeout(handle as ReturnType<typeof setTimeout>),
};

const CHOSEN: QuestionAnswerBody = {
  action: "answer",
  answers: [
    { question_id: "runner", labels: ["Vitest"], other: null },
    { question_id: "checks", labels: ["Types", "Lint"], other: null },
  ],
};

const SKIP: QuestionAnswerBody = { action: "skip", answers: [] };

async function sleep(): Promise<void> {}

async function waitFor(check: () => boolean, label: string): Promise<void> {
  const deadline = Date.now() + 3_000;

  while (!check()) {
    if (Date.now() > deadline) {
      assert.fail(`timed out waiting for ${label}`);
    }

    await new Promise((resolve) => setTimeout(resolve, 2));
  }
}

function device(api: MockApi): AppSession {
  return createAppSession({
    environment: { key: "test", label: "Test", current: true },
    api,
    storage: memoryStorage(),
    clock,
    onConversationsChanged: () => {},
    onUnauthorized: () => assert.fail("unexpected 401"),
  });
}

async function openTranscript(app: AppSession, conversationId: string): Promise<TranscriptStore> {
  const store = app.sync.view(conversationId);

  await waitFor(() => store.phase().kind === "ready", "transcript ready");
  return store;
}

function blocksOf(store: TranscriptStore): Block[] {
  return store.blocks.order().flatMap((id) => store.blocks.get(id) ?? []);
}

function questionOf(store: TranscriptStore): Extract<Block, { kind: "question" }> | undefined {
  return blocksOf(store).find((block) => block.kind === "question");
}

function replyText(store: TranscriptStore): string | undefined {
  return blocksOf(store).find((block) => block.kind === "assistant_text")?.text;
}

function hasEnded(store: TranscriptStore): boolean {
  return blocksOf(store).some((block) => block.kind === "run_status");
}

async function start(text: string) {
  const api = createMockApi({ stepDelayMs: 1 });
  const app = device(api);
  const conversationId = uuidV7();

  await app.sync.connect();
  assert.equal((await createConversation(api, conversationId, null)).kind, "created");

  const store = await openTranscript(app, conversationId);
  const environment = app.sync.snapshot().environment?.environment_id ?? assert.fail("no env");

  app.outbox.send(conversationId, text, environment);
  await waitFor(() => questionOf(store) !== undefined, "question block");

  const question = questionOf(store) ?? assert.fail("no question");

  return { api, app, conversationId, store, id: question.question_id };
}

test("answering continues the run with the chosen labels", async () => {
  const { api, app, store, id } = await start("pick /question");
  const question = questionOf(store);

  assert.ok(question?.status === "pending");
  assert.deepEqual(
    question.questions.map((each) => each.multi_select),
    [false, true],
  );
  assert.equal(api.server.listConversations().conversations[0]?.status, "needs_attention");

  const reply = await api.answerQuestion(id, CHOSEN);
  assert.equal(reply.kind === "ok" && reply.value.status, "answered");

  await waitFor(() => hasEnded(store), "run end");
  assert.equal(questionOf(store)?.status, "answered");
  assert.deepEqual(questionOf(store)?.answers, CHOSEN.answers);
  assert.equal(replyText(store), "You chose: Vitest; Types, Lint.");
  assert.equal(api.server.listConversations().conversations[0]?.status, "idle");
  app.dispose();
});

test("free text answers, replays and rejects a second answer", async () => {
  const { api, app, store, id } = await start("name it /question-text");
  const body: QuestionAnswerBody = {
    action: "answer",
    answers: [{ question_id: "name", labels: [], other: "feat/cards" }],
  };

  assert.equal(questionOf(store)?.questions[0]?.options.length, 0);
  assert.equal((await api.answerQuestion(id, body)).kind, "ok");
  await waitFor(() => hasEnded(store), "run end");
  assert.equal(replyText(store), "You chose: feat/cards.");

  const replay = await api.answerQuestion(id, body);
  const other = await api.answerQuestion(id, SKIP);

  assert.equal(replay.kind === "ok" && replay.status, 200);
  assert.equal(
    other.kind === "rejected" && `${other.status} ${other.error.error}`,
    "409 question_answered",
  );
  app.dispose();
});

test("skip resolves as skipped; an invalid answer is rejected first", async () => {
  const { api, app, store, id } = await start("pick /question");
  const partial: QuestionAnswerBody = { action: "answer", answers: [CHOSEN.answers[0]!] };

  const invalid = await api.answerQuestion(id, partial);
  assert.equal(invalid.kind === "rejected" && invalid.status, 400);

  assert.equal((await api.answerQuestion(id, SKIP)).kind, "ok");
  await waitFor(() => hasEnded(store), "run end");
  assert.equal(questionOf(store)?.status, "skipped");
  assert.equal(replyText(store), "Okay, I'll decide myself.");
  app.dispose();
});

test("a run that ends while pending expires the question", async () => {
  const { api, app, store, id } = await start("pick /question-hang");

  await waitFor(() => questionOf(store)?.status === "expired", "expired question");
  assert.ok(hasEnded(store));

  const late = await api.answerQuestion(id, SKIP);
  assert.equal(late.kind === "rejected" && late.status, 409);
  app.dispose();
});

test("one device answers and the other device's card resolves without inputs", async () => {
  const { api, app, conversationId, store, id } = await start("pick /question");
  const phone = device(api);

  await phone.sync.connect();

  const phoneStore = await openTranscript(phone, conversationId);
  const pending = questionOf(phoneStore) ?? assert.fail("no question on the phone");
  assert.equal(questionCardView(pending, { kind: "idle" }).kind, "pending");

  const [mac, late] = await Promise.all([
    sendQuestionAnswer({ api: app.api, sleep }, id, CHOSEN),
    sendQuestionAnswer({ api: phone.api, sleep }, id, SKIP),
  ]);

  assert.deepEqual([mac, late], [{ kind: "answered", status: "answered" }, { kind: "conflict" }]);
  await waitFor(() => questionOf(phoneStore)?.status === "answered", "phone sees the answer");

  const view = questionCardView(questionOf(phoneStore) ?? pending, { kind: "idle" });
  assert.deepEqual(view, {
    kind: "resolved",
    status: "answered",
    label: "Answered",
    answers: CHOSEN.answers,
  });
  assert.equal(questionOf(store)?.status, "answered");
  phone.dispose();
  app.dispose();
});

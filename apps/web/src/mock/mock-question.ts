import type {
  AgentQuestion,
  AnswerItem,
  QuestionAnswerBody,
  QuestionReply,
  ResolvedQuestionStatus,
} from "../contract/run/question-contract.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import { emit, type MockConversation, type MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";

type RunIds = { runId: string; commandId: string };

export function askMockQuestion(
  journal: MockJournal,
  conversation: MockConversation,
  ids: RunIds,
  questions: AgentQuestion[],
  onAnswered: (body: QuestionAnswerBody) => void,
): void {
  const id = uuidV7();

  journal.questions.set(id, {
    id,
    conversationId: conversation.id,
    ...ids,
    status: "pending",
    questions,
    body: null,
    onAnswered,
  });
  emit(journal, conversation, ids, {
    type: "run.question_asked",
    data: { question_id: id, questions },
  });
}

/* a run that ends leaves nothing answerable */
export function expireMockQuestions(
  journal: MockJournal,
  conversation: MockConversation,
  ids: RunIds,
): void {
  for (const question of journal.questions.values()) {
    if (question.runId === ids.runId && question.status === "pending") {
      question.status = "expired";
      emit(journal, conversation, ids, {
        type: "run.question_answered",
        data: { question_id: question.id, status: "expired", answers: [] },
      });
    }
  }
}

export function hasPendingMockQuestion(journal: MockJournal, conversationId: string): boolean {
  return [...journal.questions.values()].some(
    (question) => question.conversationId === conversationId && question.status === "pending",
  );
}

function invalidAnswer(question: AgentQuestion, answer: AnswerItem): string | null {
  const labels = new Set(question.options.map((option) => option.label));
  const otherAllowed = question.allow_other || question.options.length === 0;

  if (answer.labels.some((label) => !labels.has(label))) {
    return `unknown option for ${question.id}`;
  }

  if (!question.multi_select && answer.labels.length > 1) {
    return `${question.id} takes one option`;
  }

  if (answer.other !== null && !otherAllowed) {
    return `${question.id} takes no other answer`;
  }

  return answer.labels.length === 0 && answer.other === null
    ? `${question.id} is unanswered`
    : null;
}

export function invalidMockAnswer(
  questions: readonly AgentQuestion[],
  body: QuestionAnswerBody,
): string | null {
  if (body.action === "skip") {
    return body.answers.length === 0 ? null : "a skip carries no answers";
  }

  if (body.answers.length !== questions.length) {
    return "every question needs one answer";
  }

  for (const question of questions) {
    const answer = body.answers.find((item) => item.question_id === question.id);
    const problem = answer ? invalidAnswer(question, answer) : `${question.id} is unanswered`;

    if (problem !== null) {
      return problem;
    }
  }

  return null;
}

/* first answer wins; the same body replays */
export function answerMockQuestion(
  journal: MockJournal,
  questionId: string,
  body: QuestionAnswerBody,
): ApiResult<QuestionReply> {
  const question = journal.questions.get(questionId);
  const conversation = journal.conversations.get(question?.conversationId ?? "");

  if (!question || !conversation) {
    return rejection(journal, "not_found", "unknown question");
  }

  const status: ResolvedQuestionStatus = body.action === "skip" ? "skipped" : "answered";
  const reply = { environment_id: journal.environmentId, question_id: questionId, status };

  if (question.status !== "pending") {
    const replay = JSON.stringify(question.body) === JSON.stringify(body);

    return replay ? ok(200, reply) : rejection(journal, "question_answered", "already answered");
  }

  const problem = invalidMockAnswer(question.questions, body);

  if (problem !== null) {
    return rejection(journal, "invalid", problem);
  }

  question.status = status;
  question.body = body;
  emit(journal, conversation, question, {
    type: "run.question_answered",
    data: { question_id: questionId, status, answers: body.answers },
  });
  question.onAnswered(body);

  return ok(200, reply);
}

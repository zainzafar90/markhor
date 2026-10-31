import { fail, readExact, readUuid, type Reader } from "../contract-reader.ts";

export const QUESTION_STATUSES = ["pending", "answered", "skipped", "expired"] as const;

export type QuestionStatus = (typeof QUESTION_STATUSES)[number];

export const RESOLVED_QUESTION_STATUSES = ["answered", "skipped", "expired"] as const;

export type ResolvedQuestionStatus = (typeof RESOLVED_QUESTION_STATUSES)[number];

export const QUESTION_ACTIONS = ["answer", "skip"] as const;

export type QuestionAction = (typeof QUESTION_ACTIONS)[number];

export type QuestionOption = { label: string; description: string };

export type AgentQuestion = {
  id: string;
  header: string;
  question: string;
  options: QuestionOption[];
  multi_select: boolean;
  allow_other: boolean;
};

export type AnswerItem = { question_id: string; labels: string[]; other: string | null };

export type QuestionAnswerBody = { action: QuestionAction; answers: AnswerItem[] };

export type QuestionReply = {
  environment_id: string;
  question_id: string;
  status: ResolvedQuestionStatus;
};

export type QuestionAsked = { question_id: string; questions: AgentQuestion[] };

export type QuestionAnswered = {
  question_id: string;
  status: ResolvedQuestionStatus;
  answers: AnswerItem[];
};

export type QuestionBlockBody = {
  kind: "question";
  question_id: string;
  questions: AgentQuestion[];
  status: QuestionStatus;
  answers: AnswerItem[];
};

export type QuestionEventBody =
  | { type: "run.question_asked"; data: QuestionAsked }
  | { type: "run.question_answered"; data: QuestionAnswered };

export function questionBlockId(questionId: string): string {
  return `qst:${questionId}`;
}

function readStrings(reader: Reader, key: string): string[] {
  return reader
    .list(key)
    .map((item, index) =>
      typeof item === "string" ? item : fail(`${reader.path}.${key}[${index}]`, "expected string"),
    );
}

function readOption(value: unknown, path: string): QuestionOption {
  const option = readExact(value, path, ["label", "description"]);

  return { label: option.str("label"), description: option.str("description") };
}

export function readAgentQuestion(value: unknown, path: string): AgentQuestion {
  const question = readExact(value, path, [
    "id",
    "header",
    "question",
    "options",
    "multi_select",
    "allow_other",
  ]);

  return {
    id: question.str("id"),
    header: question.str("header"),
    question: question.str("question"),
    options: question
      .list("options")
      .map((option, index) => readOption(option, `${path}.options[${index}]`)),
    multi_select: question.bool("multi_select"),
    allow_other: question.bool("allow_other"),
  };
}

export function readAnswerItem(value: unknown, path: string): AnswerItem {
  const answer = readExact(value, path, ["question_id", "labels", "other"]);

  return {
    question_id: answer.str("question_id"),
    labels: readStrings(answer, "labels"),
    other: answer.nullableStr("other"),
  };
}

export function readQuestions(reader: Reader, key: string): AgentQuestion[] {
  return reader
    .list(key)
    .map((item, index) => readAgentQuestion(item, `${reader.path}.${key}[${index}]`));
}

export function readAnswers(reader: Reader, key: string): AnswerItem[] {
  return reader
    .list(key)
    .map((item, index) => readAnswerItem(item, `${reader.path}.${key}[${index}]`));
}

export function readQuestionAnswerBody(value: unknown): QuestionAnswerBody {
  const body = readExact(value, "answer", ["action", "answers"]);

  return { action: body.oneOf("action", QUESTION_ACTIONS), answers: readAnswers(body, "answers") };
}

export function readQuestionReply(value: unknown): QuestionReply {
  const reply = readExact(value, "question", ["environment_id", "question_id", "status"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    question_id: readUuid(reply, "question_id"),
    status: reply.oneOf("status", RESOLVED_QUESTION_STATUSES),
  };
}

export function readQuestionAsked(value: unknown, path: string): QuestionAsked {
  const data = readExact(value, path, ["question_id", "questions"]);

  return {
    question_id: readUuid(data, "question_id"),
    questions: readQuestions(data, "questions"),
  };
}

export function readQuestionAnswered(value: unknown, path: string): QuestionAnswered {
  const data = readExact(value, path, ["question_id", "status", "answers"]);

  return {
    question_id: readUuid(data, "question_id"),
    status: data.oneOf("status", RESOLVED_QUESTION_STATUSES),
    answers: readAnswers(data, "answers"),
  };
}

export function readQuestionBlockBody(block: Reader): QuestionBlockBody {
  return {
    kind: "question",
    question_id: readUuid(block, "question_id"),
    questions: readQuestions(block, "questions"),
    status: block.oneOf("status", QUESTION_STATUSES),
    answers: readAnswers(block, "answers"),
  };
}

export function readQuestionEvent(
  type: QuestionEventBody["type"],
  value: unknown,
  path: string,
): QuestionEventBody {
  if (type === "run.question_asked") {
    return { type, data: readQuestionAsked(value, path) };
  }

  return { type, data: readQuestionAnswered(value, path) };
}

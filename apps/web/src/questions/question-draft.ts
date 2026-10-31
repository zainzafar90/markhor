import type {
  AgentQuestion,
  AnswerItem,
  QuestionAnswerBody,
} from "../contract/run/question-contract.ts";

export type DraftEntry = { labels: readonly string[]; other: string };

export type QuestionDraft = Readonly<Record<string, DraftEntry>>;

export type NumberedOption = { question: AgentQuestion; label: string };

const EMPTY_ENTRY: DraftEntry = { labels: [], other: "" };

/* keys 1-9 only */
const MAX_NUMBERED = 9;

export const SKIP_BODY: QuestionAnswerBody = { action: "skip", answers: [] };

export function entryOf(draft: QuestionDraft, questionId: string): DraftEntry {
  return draft[questionId] ?? EMPTY_ENTRY;
}

export function acceptsOther(question: AgentQuestion): boolean {
  return question.allow_other || question.options.length === 0;
}

export function pickOption(
  draft: QuestionDraft,
  question: AgentQuestion,
  label: string,
): QuestionDraft {
  const entry = entryOf(draft, question.id);

  if (!question.multi_select) {
    return { ...draft, [question.id]: { labels: [label], other: "" } };
  }

  const labels = entry.labels.includes(label)
    ? entry.labels.filter((each) => each !== label)
    : [...entry.labels, label];

  return { ...draft, [question.id]: { ...entry, labels } };
}

/* one choice: typing replaces the picked option */
export function setOther(
  draft: QuestionDraft,
  question: AgentQuestion,
  text: string,
): QuestionDraft {
  const entry = entryOf(draft, question.id);
  const clearsPick = !question.multi_select && text.trim() !== "";

  return { ...draft, [question.id]: { labels: clearsPick ? [] : entry.labels, other: text } };
}

export function isAnswered(question: AgentQuestion, entry: DraftEntry): boolean {
  return entry.labels.length > 0 || (acceptsOther(question) && entry.other.trim() !== "");
}

export function canSubmit(questions: readonly AgentQuestion[], draft: QuestionDraft): boolean {
  return questions.every((question) => isAnswered(question, entryOf(draft, question.id)));
}

function answerItem(question: AgentQuestion, entry: DraftEntry): AnswerItem {
  const other = entry.other.trim();

  return {
    question_id: question.id,
    labels: [...entry.labels],
    other: acceptsOther(question) && other !== "" ? other : null,
  };
}

export function answerBody(
  questions: readonly AgentQuestion[],
  draft: QuestionDraft,
): QuestionAnswerBody {
  return {
    action: "answer",
    answers: questions.map((question) => answerItem(question, entryOf(draft, question.id))),
  };
}

/* options are numbered across the whole card */
export function numberedOptions(questions: readonly AgentQuestion[]): NumberedOption[] {
  return questions
    .flatMap((question) => question.options.map((option) => ({ question, label: option.label })))
    .slice(0, MAX_NUMBERED);
}

export function optionForKey(
  questions: readonly AgentQuestion[],
  key: string,
): NumberedOption | null {
  const index = Number(key) - 1;

  if (!/^[1-9]$/.test(key)) {
    return null;
  }

  return numberedOptions(questions)[index] ?? null;
}

export function answerSummary(answer: AnswerItem): string {
  return [...answer.labels, ...(answer.other === null ? [] : [answer.other])].join(", ");
}

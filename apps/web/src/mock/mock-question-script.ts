import type { AgentQuestion, QuestionAnswerBody } from "../contract/run/question-contract.ts";

const CHOICES: AgentQuestion[] = [
  {
    id: "runner",
    header: "Test runner",
    question: "Which test runner should I use?",
    options: [
      { label: "Node test", description: "Built in, no dependency" },
      { label: "Vitest", description: "Fast, Vite-native" },
    ],
    multi_select: false,
    allow_other: true,
  },
  {
    id: "checks",
    header: "Checks",
    question: "Which checks should run before each commit?",
    options: [
      { label: "Types", description: "tsc --noEmit" },
      { label: "Lint", description: "oxlint over src" },
      { label: "Format", description: "oxfmt --check" },
    ],
    multi_select: true,
    allow_other: false,
  },
];

const FREE_TEXT: AgentQuestion[] = [
  {
    id: "name",
    header: "Branch",
    question: "What should I call the new branch?",
    options: [],
    multi_select: false,
    allow_other: true,
  },
];

export function questionsFor(text: string): AgentQuestion[] {
  return text.includes("/question-text") ? FREE_TEXT : CHOICES;
}

export function answeredText(body: QuestionAnswerBody): string {
  if (body.action === "skip") {
    return "Okay, I'll decide myself.";
  }

  const picks = body.answers.map((answer) =>
    [...answer.labels, ...(answer.other === null ? [] : [answer.other])].join(", "),
  );

  return `You chose: ${picks.join("; ")}.`;
}

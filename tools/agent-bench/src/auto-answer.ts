import { isObject } from "./spec-read.ts";

export type Decision = "allow" | "deny";

export type AnswerItem = { question_id: string; labels: string[]; other: string | null };

export type QuestionReply =
  | { action: "answer"; answers: AnswerItem[] }
  | { action: "skip"; answers: [] };

export const FIXED_OTHER_ANSWER =
  "No preference. Choose what the task and the existing code suggest, and keep going.";

const ABSOLUTE_PATH = /(?:^|[\s'"=:(,])((?:\/|~\/)[^\s'"`;|&<>)]*)/g;
const ALWAYS_SAFE = ["/dev/null", "/dev/stdout", "/dev/stderr"];

function insideFolder(path: string, folder: string): boolean {
  const clean = folder.replace(/\/+$/, "");

  return path === clean || path.startsWith(`${clean}/`);
}

/* any absolute path outside the worktree is denied */
export function decideApproval(summary: string, worktree: string): Decision {
  for (const match of summary.matchAll(ABSOLUTE_PATH)) {
    const path = match[1] ?? "";

    if (path.includes("..") || path.startsWith("~")) {
      return "deny";
    }

    if (!ALWAYS_SAFE.includes(path) && !insideFolder(path, worktree)) {
      return "deny";
    }
  }

  return "allow";
}

function firstLabel(question: Record<string, unknown>): string | null {
  const options = question["options"];

  if (!Array.isArray(options)) {
    return null;
  }

  const first: unknown = options[0];

  return isObject(first) && typeof first["label"] === "string" ? first["label"] : null;
}

/* fixed script: first option, else a fixed free-text answer */
export function answerQuestions(questions: unknown): QuestionReply {
  if (!Array.isArray(questions)) {
    return { action: "skip", answers: [] };
  }

  const answers: AnswerItem[] = [];

  for (const question of questions) {
    if (!isObject(question) || typeof question["id"] !== "string") {
      return { action: "skip", answers: [] };
    }

    const label = firstLabel(question);

    if (label !== null) {
      answers.push({ question_id: question["id"], labels: [label], other: null });
    } else if (question["allow_other"] === true) {
      answers.push({ question_id: question["id"], labels: [], other: FIXED_OTHER_ANSWER });
    } else {
      return { action: "skip", answers: [] };
    }
  }

  return { action: "answer", answers };
}

import { readdirSync } from "node:fs";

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
const SYSTEM_ROOTS = ["/bin", "/usr", "/lib", "/lib64", "/opt", "/tmp"];
const TOOLCHAIN_DIRS = [".cargo", ".rustup", ".local", ".cache", ".npm", ".pnpm-store"];
const FALLBACK_ROOTS = [
  "bin",
  "boot",
  "dev",
  "etc",
  "home",
  "lib",
  "opt",
  "proc",
  "root",
  "srv",
  "sys",
  "tmp",
  "usr",
  "var",
  "Users",
];
const ROOT_LIKE = /^[/*]+$/;
const ROOT_WIPE =
  /(?:^|[\s;&|(])(?:sudo\s+)?(?:rm|mv|chmod|chown|dd|mkfs|truncate|shred)\b[^\n;&|]*\s\/+\*?(?=\s|$|[;&|)])/m;

function hostRoots(): ReadonlySet<string> {
  try {
    return new Set([...readdirSync("/"), ...FALLBACK_ROOTS]);
  } catch {
    return new Set(FALLBACK_ROOTS);
  }
}

const HOST_ROOTS = hostRoots();

function insideFolder(path: string, folder: string): boolean {
  const clean = folder.replace(/\/+$/, "");

  return path === clean || path.startsWith(`${clean}/`);
}

function homeOf(worktree: string): string | null {
  const match = /^(\/home\/[^/]+|\/Users\/[^/]+)\//.exec(worktree);

  return match?.[1] ?? null;
}

/* system programs, toolchains and scratch are not task writes */
function isSafePath(path: string, worktree: string): boolean {
  if (ALWAYS_SAFE.includes(path) || insideFolder(path, worktree)) {
    return true;
  }

  if (SYSTEM_ROOTS.some((root) => insideFolder(path, root))) {
    return true;
  }

  const home = homeOf(worktree);

  return home !== null && TOOLCHAIN_DIRS.some((dir) => insideFolder(path, `${home}/${dir}`));
}

/* code comments, routes and regexes look like paths */
function isHostPath(path: string, roots: ReadonlySet<string>): boolean {
  const first = path.split("/")[1] ?? "";

  return roots.has(first);
}

/* other absolute paths outside the worktree are denied */
export function decideApproval(
  summary: string,
  worktree: string,
  roots: ReadonlySet<string> = HOST_ROOTS,
): Decision {
  if (ROOT_WIPE.test(summary)) {
    return "deny";
  }

  for (const match of summary.matchAll(ABSOLUTE_PATH)) {
    const path = match[1] ?? "";

    if (path.includes("..") || path.startsWith("~")) {
      return "deny";
    }

    if (ROOT_LIKE.test(path)) {
      continue;
    }

    if (!isHostPath(path, roots)) {
      continue;
    }

    if (!isSafePath(path, worktree)) {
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

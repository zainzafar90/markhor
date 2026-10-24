import { createContext } from "react";

export type RunOutcome = { kind: "sent" } | { kind: "failed"; message: string };

export type RunCommand = (code: string) => RunOutcome;

/* null outside assistant replies: no Run button */
export const CodeRunContext = createContext<RunCommand | null>(null);

const SHELL_LANGUAGES = new Set(["bash", "sh", "zsh", "shell", "console"]);

export const RUN_PROMPT = "Run this command and show me the output:";

export function isShellLanguage(language: string | null): boolean {
  return language !== null && SHELL_LANGUAGES.has(language.trim().toLowerCase());
}

/* the fence outgrows any backtick run inside */
export function runCommandMessage(code: string): string {
  const runs = code.match(/`+/g) ?? [];
  const longest = Math.max(2, ...runs.map((run) => run.length));
  const fence = "`".repeat(longest + 1);

  return `${RUN_PROMPT}\n\n${fence}bash\n${code.replace(/\n+$/, "")}\n${fence}`;
}

export function lineCountLabel(count: number): string {
  return count === 1 ? "1 line" : `${count} lines`;
}

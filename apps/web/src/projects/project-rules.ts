import type { Harness } from "../contract/agent/harness-contract.ts";
import type { EnvironmentInfo } from "../contract/workspace/environment-info-contract.ts";

/* mirrors the route table; the server still decides */
const FOLDER_NAME = /^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/;
const CONTROL_CHARS = /\p{Cc}/u;
const SCP_URL = /^[^\s@/]+@[^\s:/]+:\S+$/;
const GITHUB_SHORTHAND = /^[A-Za-z0-9_][A-Za-z0-9._-]*\/[A-Za-z0-9_][A-Za-z0-9._-]*$/;

export const MAX_REFERENCES = 20;
export const MAX_HINT_CHARS = 200;

export function folderNameProblem(name: string): string | null {
  if (name === "") {
    return "Give the folder a name.";
  }

  if (!FOLDER_NAME.test(name)) {
    return "Use letters, numbers, dots, dashes or underscores; start with a letter or number.";
  }

  return null;
}

export function displayNameProblem(name: string): string | null {
  if (name.trim() === "") {
    return "The name can't be empty.";
  }

  if ([...name].length > 100) {
    return "Keep the name to 100 characters.";
  }

  return CONTROL_CHARS.test(name) ? "The name can't hold control characters." : null;
}

export function cloneUrlProblem(url: string): string | null {
  if (url.startsWith("-") || url.startsWith("file:")) {
    return "That URL isn't allowed.";
  }

  if (
    url.startsWith("https://") ||
    url.startsWith("ssh://") ||
    SCP_URL.test(url) ||
    GITHUB_SHORTHAND.test(url)
  ) {
    return null;
  }

  return "Use an https://, ssh:// or user@host:path URL, or GitHub owner/repo.";
}

/* last URL segment without .git */
export function cloneFolderName(url: string): string {
  const segment = url.replace(/\/+$/, "").split(/[/:]/).at(-1) ?? "";

  return segment.replace(/\.git$/, "");
}

export function hintProblem(hint: string): string | null {
  if ([...hint].length > MAX_HINT_CHARS) {
    return `Keep the hint to ${MAX_HINT_CHARS} characters.`;
  }

  return /[\r\n]/.test(hint) ? "Keep the hint to one line." : null;
}

export function baseName(path: string): string {
  return path.replace(/\/+$/, "").split("/").at(-1) ?? path;
}

/* older servers stay silent: keep the editor */
export function keepsReferences(environment: EnvironmentInfo | null, harness: Harness): boolean {
  const listed = environment?.reference_harnesses;

  return listed === undefined || listed.includes(harness);
}

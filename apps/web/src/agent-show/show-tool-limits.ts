/* mirrors the server limits in the show-and-suggest spec */
export const MAX_FILES = 4;
export const MAX_CAPTION = 200;
export const MAX_RECAP = 300;
export const MAX_QUESTION = 100;
export const MAX_REPLIES = 2;
export const MAX_REPLY = 24;

const DRIVE = /^[A-Za-z]:/;

/* counted in characters, not UTF-16 units */
export function charCount(text: string): number {
  return Array.from(text).length;
}

export function isRelativePath(path: string): boolean {
  if (path === "" || path.startsWith("/") || path.includes("\0") || path.includes("\\")) {
    return false;
  }

  return !DRIVE.test(path) && !path.split("/").includes("..");
}

/* trimmed text within the limit, else null */
export function boundedText(value: string, max: number): string | null {
  const text = value.trim();
  const size = charCount(text);

  return size === 0 || size > max ? null : text;
}

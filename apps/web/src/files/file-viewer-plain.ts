import { HIGHLIGHT_LIMIT_CHARS, knownLanguage } from "../markdown/code/markdown-highlight.ts";
import type { HitRange } from "./file-viewer-lines.ts";

/* no tones to draw, so no span per line is needed */
export function isPlainText(text: string, language: string | null): boolean {
  return knownLanguage(language) === null || text.length > HIGHLIGHT_LIMIT_CHARS;
}

/* the same count as splitting at every newline */
export function lineCountOf(text: string): number {
  let count = 1;

  for (let at = text.indexOf("\n"); at !== -1; at = text.indexOf("\n", at + 1)) {
    count += 1;
  }

  return count;
}

function startOfLine(text: string, line: number): number {
  let start = 0;

  for (let seen = 0; seen < line; seen += 1) {
    const at = text.indexOf("\n", start);

    if (at === -1) {
      return text.length;
    }

    start = at + 1;
  }

  return start;
}

/* the lines first..last, cut out of the text with no break after them */
export function splitAtLines(
  text: string,
  range: HitRange,
): { before: string; hit: string; after: string } {
  const start = startOfLine(text, range.first);
  const next = text.indexOf("\n", startOfLine(text, range.last));
  const end = next === -1 ? text.length : next;

  return { before: text.slice(0, start), hit: text.slice(start, end), after: text.slice(end) };
}

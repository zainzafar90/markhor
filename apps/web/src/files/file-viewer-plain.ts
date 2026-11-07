import { HIGHLIGHT_LIMIT_CHARS, knownLanguage } from "../markdown/code/markdown-highlight.ts";

/* no tones means no span per line */
export function isPlainText(text: string, language: string | null): boolean {
  return knownLanguage(language) === null || text.length > HIGHLIGHT_LIMIT_CHARS;
}

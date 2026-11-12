export const MAX_FIND_CHARS = 200;

const MAX_WORDS = 32;

/* Rust's char::is_alphanumeric, like the server */
const WORD_CHAR = "[\\p{Alphabetic}\\p{N}]";

const SEPARATORS = /[^\p{Alphabetic}\p{N}]+/u;

export type MatchSpan = { start: number; end: number };

/* one letter matches nearly everything; wait for more */
export function isBroad(query: string): boolean {
  return [...query.trim()].length === 1;
}

/* fast typing waits the full debounce */
export function settleMs(
  query: string,
  debounceMs: number,
  quickMs: number = debounceMs,
  sinceKeyMs: number = 0,
): number {
  if (isBroad(query)) {
    return debounceMs * 4;
  }

  return sinceKeyMs >= debounceMs ? quickMs : debounceMs;
}

export function clipQuery(raw: string): { query: string; cut: boolean } {
  const chars = [...raw];
  const clipped = chars.slice(0, MAX_FIND_CHARS).join("");
  const words = [...clipped.matchAll(/[\p{Alphabetic}\p{N}]+/gu)];
  const extra = words[MAX_WORDS];

  return {
    query: extra ? clipped.slice(0, extra.index).trimEnd() : clipped,
    cut: chars.length > MAX_FIND_CHARS || extra !== undefined,
  };
}

/* lowercased letter and digit runs, in order */
export function findWords(query: string): string[] {
  return query
    .split(SEPARATORS)
    .filter((word) => word !== "")
    .slice(0, MAX_WORDS)
    .map((word) => word.toLowerCase());
}

/* words hold only letters and digits, never syntax */
export function phrasePattern(words: readonly string[]): RegExp | null {
  if (words.length === 0) {
    return null;
  }

  const whole = words
    .slice(0, -1)
    .map((word) => `${word}(?!${WORD_CHAR})[^\\p{Alphabetic}\\p{N}]+`);

  return new RegExp(`(?<!${WORD_CHAR})${whole.join("")}${words.at(-1) ?? ""}`, "giu");
}

/* non-overlapping, in text order */
export function matchSpans(text: string, pattern: RegExp | null): MatchSpan[] {
  if (pattern === null) {
    return [];
  }

  const spans: MatchSpan[] = [];

  for (const found of text.matchAll(pattern)) {
    spans.push({ start: found.index, end: found.index + found[0].length });
  }

  return spans;
}

export function countMatches(text: string, pattern: RegExp | null): number {
  return matchSpans(text, pattern).length;
}

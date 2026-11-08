/* ported from T3 Code (MIT): packages/client-runtime/src/work-log/commandLabel.ts */

export type Word = { value: string; end: number };

const WINDOWS_PATH = /^(?:[A-Za-z]:|\.{1,2})(?:\\\S*)?$/u;
const KEPT_ESCAPES = new Set(['"', "\\", "$", "`", "\n"]);

/* null: quote or escape left open */
export function readWord(text: string, start: number): Word | null {
  let value = "";
  let quote: '"' | "'" | null = null;
  let index = start;

  while (index < text.length) {
    const char = text.charAt(index);

    if (quote === null && /\s/u.test(char)) {
      break;
    }

    if (char === "\\" && quote !== "'") {
      const next = text.charAt(index + 1);
      const literal =
        (quote === '"' || WINDOWS_PATH.test(value)) && next !== "" && !KEPT_ESCAPES.has(next);

      if (!literal && next === "") {
        return null;
      }

      value += literal ? char : next;
      index += literal ? 1 : 2;
      continue;
    }

    if (quote !== null && char === quote) {
      quote = null;
    } else if (quote === null && (char === '"' || char === "'")) {
      quote = char;
    } else {
      value += char;
    }

    index += 1;
  }

  return quote === null ? { value, end: index } : null;
}

export function skipSpace(text: string, start: number): number {
  let index = start;

  while (index < text.length && /\s/u.test(text.charAt(index))) {
    index += 1;
  }

  return index;
}

/* null: unbalanced quoting */
export function tokenize(text: string): string[] | null {
  const tokens: string[] = [];
  let index = skipSpace(text, 0);

  while (index < text.length) {
    const word = readWord(text, index);

    if (word === null) {
      return null;
    }

    tokens.push(word.value);
    index = skipSpace(text, word.end);
  }

  return tokens;
}

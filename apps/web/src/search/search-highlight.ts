export type HighlightPart = { text: string; match: boolean };

/* longest first, so "test" wins over "te" */
function queryWords(query: string): string[] {
  const words = query
    .toLowerCase()
    .split(/\s+/)
    .filter((word) => word !== "");

  return [...new Set(words)].toSorted((left, right) => right.length - left.length);
}

function matchLength(text: string, at: number, words: readonly string[]): number {
  const word = words.find(
    (candidate) => text.slice(at, at + candidate.length).toLowerCase() === candidate,
  );

  return word?.length ?? 0;
}

/* plain string matching; the query is never a regex */
export function splitHighlights(text: string, query: string): HighlightPart[] {
  const words = queryWords(query);
  const parts: HighlightPart[] = [];
  let plainStart = 0;
  let at = 0;

  while (at < text.length) {
    const length = words.length === 0 ? 0 : matchLength(text, at, words);

    if (length === 0) {
      at += 1;
      continue;
    }

    if (at > plainStart) {
      parts.push({ text: text.slice(plainStart, at), match: false });
    }

    parts.push({ text: text.slice(at, at + length), match: true });
    at += length;
    plainStart = at;
  }

  if (plainStart < text.length) {
    parts.push({ text: text.slice(plainStart), match: false });
  }

  return parts;
}

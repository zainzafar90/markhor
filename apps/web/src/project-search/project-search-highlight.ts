import type { ParsedQuery } from "./project-search-query.ts";

export type Span = { text: string; match: boolean };

const MAX_SPANS = 40;

function escapeRegExp(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

/* null: nothing to mark, or a pattern JavaScript cannot read */
function matcher(query: ParsedQuery): RegExp | null {
  if (query.text === "") {
    return null;
  }

  const source = query.regex ? query.text : escapeRegExp(query.text);
  const wrapped = query.wholeWord ? `\\b(?:${source})\\b` : source;

  try {
    return new RegExp(wrapped, query.caseSensitive ? "g" : "gi");
  } catch {
    return null;
  }
}

/* the server sends text only, so ranges come from the line itself */
export function splitMatches(line: string, query: ParsedQuery): Span[] {
  const pattern = matcher(query);

  if (pattern === null) {
    return [{ text: line, match: false }];
  }

  const spans: Span[] = [];
  let at = 0;

  for (const found of line.matchAll(pattern)) {
    if (found[0] === "" || spans.length >= MAX_SPANS) {
      continue;
    }

    if (found.index > at) {
      spans.push({ text: line.slice(at, found.index), match: false });
    }

    spans.push({ text: found[0], match: true });
    at = found.index + found[0].length;
  }

  if (at < line.length) {
    spans.push({ text: line.slice(at), match: false });
  }

  return spans.length === 0 ? [{ text: line, match: false }] : spans;
}

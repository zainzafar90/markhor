import type { FileRef, ScanPart } from "../file-links/file-link-scan.ts";
import type { ParsedQuery } from "./project-search-queries.ts";

export type Span = { text: string; match: boolean };

const MAX_SPANS = 40;

function escapeRegExp(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

/* null: nothing to mark, or unreadable pattern */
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

const compiled = new WeakMap<ParsedQuery, RegExp | null>();

/* a list marks many lines with one query */
function matcherFor(query: ParsedQuery): RegExp | null {
  if (!compiled.has(query)) {
    compiled.set(query, matcher(query));
  }

  return compiled.get(query) ?? null;
}

/* server sends text only; ranges come from line */
export function splitMatches(line: string, query: ParsedQuery): Span[] {
  const pattern = matcherFor(query);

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

export type Segment = { text: string; match: boolean; ref: FileRef | null };

/* cut at every span and path edge */
export function linkSegments(spans: readonly Span[], parts: readonly ScanPart[]): Segment[] {
  const segments: Segment[] = [];
  let spanAt = 0;
  let partAt = 0;
  let spanUsed = 0;
  let partUsed = 0;

  while (spanAt < spans.length) {
    const span = spans[spanAt];
    const part = parts[partAt];

    if (span === undefined) {
      break;
    }

    const take =
      part === undefined ? span.text.length - spanUsed : spanLeft(span, part, spanUsed, partUsed);

    if (take > 0) {
      segments.push({
        text: span.text.slice(spanUsed, spanUsed + take),
        match: span.match,
        ref: part?.kind === "ref" ? part.ref : null,
      });
    }

    spanUsed += take;
    partUsed += take;

    if (spanUsed >= span.text.length) {
      spanAt += 1;
      spanUsed = 0;
    }

    if (part !== undefined && partUsed >= part.text.length) {
      partAt += 1;
      partUsed = 0;
    }
  }

  return segments;
}

function spanLeft(span: Span, part: ScanPart, spanUsed: number, partUsed: number): number {
  return Math.min(span.text.length - spanUsed, part.text.length - partUsed);
}

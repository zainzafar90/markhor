import type { InlineScan } from "./markdown-mend-marks.ts";

export type UrlEnd = { kind: "closed"; at: number } | { kind: "typing" } | { kind: "not_url" };

const SPACE = /\s/;

function titleCloser(char: string): string | null {
  if (char === '"' || char === "'") {
    return char;
  }

  return char === "(" ? ")" : null;
}

function skipSpace(scan: InlineScan, text: string, from: number): number {
  let at = from;

  while (at < text.length && SPACE.test(text.charAt(at))) {
    scan.urlBudget -= 1;
    at += 1;
  }

  return at;
}

/* ")" after optional space at from */
function linkClose(scan: InlineScan, text: string, from: number): UrlEnd {
  const at = skipSpace(scan, text, from);

  if (at >= text.length) {
    return { kind: "typing" };
  }

  return text.charAt(at) === ")" ? { kind: "closed", at } : { kind: "not_url" };
}

/* after the destination: an optional title, then ")" */
function titleEnd(scan: InlineScan, text: string, from: number): UrlEnd {
  const start = skipSpace(scan, text, from);
  const open = text.charAt(start);
  const closer = titleCloser(open);

  if (start >= text.length || open === ")") {
    return linkClose(scan, text, start);
  }

  if (closer === null) {
    return { kind: "not_url" };
  }

  for (let at = start + 1; at < text.length; at += 1) {
    const char = text.charAt(at);

    scan.urlBudget -= 1;

    if (char === closer) {
      return linkClose(scan, text, at + 1);
    }

    if (scan.urlBudget < 0 || (open === "(" && char === "(")) {
      return { kind: "not_url" };
    }

    at += char === "\\" ? 1 : 0;
  }

  return { kind: "typing" };
}

/* budget bounds rescans */
export function urlEnd(scan: InlineScan, text: string, from: number): UrlEnd {
  let depth = 0;

  for (let at = from; at < text.length; at += 1) {
    const char = text.charAt(at);

    scan.urlBudget -= 1;

    if (scan.urlBudget < 0) {
      return { kind: "not_url" };
    }

    if (SPACE.test(char)) {
      return titleEnd(scan, text, at);
    }

    if (char === "(") {
      depth += 1;
    } else if (char === ")" && depth === 0) {
      return { kind: "closed", at };
    } else if (char === ")") {
      depth -= 1;
    }
  }

  return { kind: "typing" };
}

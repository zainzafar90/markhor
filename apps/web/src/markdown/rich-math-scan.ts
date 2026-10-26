export type MathOptions = { singleDollar: boolean };

/* raw: the exact source, for code nodes that must stay literal */
export type MathSpan = { tex: string; display: boolean; raw: string };

export type MathScan = { text: string; spans: MathSpan[] };

export const MAX_TEX_CHARS = 8_000;

export const MAX_MATH_SPANS = 1_000;

/* private-use marks: markdown leaves them alone */
const MARK_OPEN = "";

const MARK_CLOSE = "";

const MARK = /(\d+)/g;

const FENCE_OPEN = /^ {0,3}(`{3,}|~{3,})/;

type Found = { tex: string; display: boolean; end: number };

function isBlankGap(source: string, newline: number): boolean {
  const next = source.indexOf("\n", newline + 1);

  return source.slice(newline + 1, next === -1 ? source.length : next).trim() === "";
}

/* index of the closer, or -1: blank line, size cap or end stops the search */
function closerAt(source: string, from: number, closer: string, oneLine: boolean): number {
  const limit = Math.min(source.length, from + MAX_TEX_CHARS + closer.length);

  for (let at = from; at < limit; at += 1) {
    const char = source.charAt(at);

    if (char === "\n" && (oneLine || isBlankGap(source, at))) {
      return -1;
    }

    if (source.startsWith(closer, at)) {
      return at;
    }

    if (char === "\\") {
      at += 1;
    }
  }

  return -1;
}

function span(source: string, open: number, length: number, closer: string): Found | null {
  const start = open + length;
  const close = closerAt(source, start, closer, false);
  const tex = close === -1 ? "" : source.slice(start, close).trim();

  return tex === "" ? null : { tex, display: closer !== "\\)", end: close + closer.length };
}

function plainAfter(source: string, at: number): boolean {
  const next = source.charAt(at);

  return next !== "" && !/\s/.test(next);
}

/* pandoc's rule: no space inside the dollars, no digit after the closer */
function singleDollar(source: string, open: number): Found | null {
  if (source.charAt(open + 1) === "$" || !plainAfter(source, open + 1)) {
    return null;
  }

  let close = closerAt(source, open + 1, "$", true);

  while (close !== -1) {
    const spaced = /\s/.test(source.charAt(close - 1));
    const digit = /\d/.test(source.charAt(close + 1));

    if (!spaced && !digit && close > open + 1) {
      return { tex: source.slice(open + 1, close), display: false, end: close + 1 };
    }

    close = closerAt(source, close + 1, "$", true);
  }

  return null;
}

function matchAt(source: string, at: number, options: MathOptions): Found | null {
  if (source.startsWith("$$", at)) {
    return span(source, at, 2, "$$");
  }

  if (source.startsWith("\\[", at)) {
    return span(source, at, 2, "\\]");
  }

  if (source.startsWith("\\(", at)) {
    return span(source, at, 2, "\\)");
  }

  return options.singleDollar && source.charAt(at) === "$" ? singleDollar(source, at) : null;
}

/* index past the closing run of a code span, or -1 */
function codeSpanEnd(source: string, from: number, length: number): number {
  let at = from + length;

  while (at < source.length) {
    const next = source.indexOf("`", at);

    if (next === -1) {
      return -1;
    }

    let run = 0;

    while (source.charAt(next + run) === "`") {
      run += 1;
    }

    if (run === length) {
      return next + run;
    }

    at = next + run;
  }

  return -1;
}

/* index past the fenced block starting at this line */
function fenceEnd(source: string, start: number, fence: string): number {
  const closer = new RegExp(`^ {0,3}${fence.charAt(0)}{${fence.length},}[ \\t]*$`);
  let line = source.indexOf("\n", start);

  while (line !== -1) {
    const next = source.indexOf("\n", line + 1);
    const text = source.slice(line + 1, next === -1 ? source.length : next);

    if (closer.test(text)) {
      return next === -1 ? source.length : next;
    }

    line = next;
  }

  return source.length;
}

function backtickRun(source: string, at: number): number {
  let run = 0;

  while (source.charAt(at + run) === "`") {
    run += 1;
  }

  return run;
}

/* closed formulas become marks; unclosed ones stay source */
export function scanMath(input: string, options: MathOptions): MathScan {
  const source = input.replaceAll(MARK_OPEN, "�").replaceAll(MARK_CLOSE, "�");
  const spans: MathSpan[] = [];
  let text = "";
  let at = 0;

  while (at < source.length) {
    const lineStart = at === 0 || source.charAt(at - 1) === "\n";
    const fence = lineStart ? (FENCE_OPEN.exec(source.slice(at, at + 200))?.[1] ?? null) : null;

    if (fence !== null) {
      const end = fenceEnd(source, at, fence);

      text += source.slice(at, end);
      at = end;
      continue;
    }

    const run = backtickRun(source, at);
    const codeEnd = run > 0 ? codeSpanEnd(source, at, run) : -1;

    if (codeEnd !== -1) {
      text += source.slice(at, codeEnd);
      at = codeEnd;
      continue;
    }

    const found = spans.length < MAX_MATH_SPANS ? matchAt(source, at, options) : null;

    if (found !== null) {
      text += `${MARK_OPEN}${spans.length}${MARK_CLOSE}`;
      spans.push({ tex: found.tex, display: found.display, raw: source.slice(at, found.end) });
      at = found.end;
      continue;
    }

    const step = source.charAt(at) === "\\" ? 2 : Math.max(run, 1);

    text += source.slice(at, at + step);
    at += step;
  }

  return { text, spans };
}

/* literal nodes get their source back */
export function restoreMath(text: string, spans: readonly MathSpan[]): string {
  return text.replace(MARK, (whole, index: string) => spans[Number(index)]?.raw ?? whole);
}

export function splitMathMarks(text: string, spans: readonly MathSpan[]): Array<string | MathSpan> {
  const parts: Array<string | MathSpan> = [];
  let last = 0;

  for (const match of text.matchAll(MARK)) {
    const found = spans[Number(match[1])];

    if (found === undefined) {
      continue;
    }

    if (match.index > last) {
      parts.push(text.slice(last, match.index));
    }

    parts.push(found);
    last = match.index + match[0].length;
  }

  if (last < text.length) {
    parts.push(text.slice(last));
  }

  return parts;
}

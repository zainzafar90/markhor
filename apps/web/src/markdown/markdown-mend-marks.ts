export type MarkChar = "*" | "_" | "~";

/* at: index just past the run */
export type OpenMark = { char: MarkChar; length: number; at: number };

/* one stack per delimiter keeps closing O(1) */
export type InlineScan = {
  marks: Record<MarkChar, OpenMark[]>;
  brackets: number[];
  code: { ticks: number; at: number } | null;
  lastContent: number;
  pendingUrl: number;
  urlBudget: number;
};

export type UrlEnd = { kind: "closed"; at: number } | { kind: "typing" } | { kind: "not_url" };

const WORD = /[\p{L}\p{N}]/u;

const SPACE = /\s/;

export function newScan(text: string): InlineScan {
  return {
    marks: { "*": [], _: [], "~": [] },
    brackets: [],
    code: null,
    lastContent: -1,
    pendingUrl: -1,
    urlBudget: 2 * text.length + 4_096,
  };
}

export function openMarks(scan: InlineScan): OpenMark[] {
  return [...scan.marks["*"], ...scan.marks._, ...scan.marks["~"]];
}

/* marks opened at or after from stay literal */
export function dropMarksFrom(scan: InlineScan, from: number): void {
  for (const stack of Object.values(scan.marks)) {
    while ((stack.at(-1)?.at ?? -1) >= from) {
      stack.pop();
    }
  }
}

export function runLength(text: string, at: number): number {
  let end = at;

  while (text.charAt(end) === text.charAt(at)) {
    end += 1;
  }

  return end - at;
}

function closeInnermost(scan: InlineScan, char: MarkChar, run: number): number {
  const stack = scan.marks[char];
  const mark = stack.pop();

  if (mark === undefined) {
    return run;
  }

  const taken = Math.min(run, mark.length);
  const left = mark.length - taken;

  dropMarksFrom(scan, mark.at + 1);

  if (left > 0) {
    stack.push({ ...mark, length: left });
  }

  return run - taken;
}

export function scanMarkRun(
  scan: InlineScan,
  char: MarkChar,
  text: string,
  at: number,
  run: number,
): void {
  const end = at + run;
  const before = text.charAt(at - 1);
  const after = text.charAt(end);

  /* GFM strikethrough is exactly ~~ */
  if (char === "~" && run > 2) {
    scan.lastContent = end - 1;
    return;
  }

  /* intraword _ and single * stay literal: 2*3 */
  const intraword = WORD.test(before) && WORD.test(after);

  if (intraword && (char === "_" || (char === "*" && run === 1))) {
    scan.lastContent = end - 1;
    return;
  }

  const canClose = before !== "" && !SPACE.test(before);
  const canOpen = after !== "" && !SPACE.test(after);
  const rest = canClose ? closeInnermost(scan, char, run) : run;

  if (rest === 0) {
    return;
  }

  /* a lone ~ only finishes a half-streamed closer */
  if (canOpen && (char !== "~" || rest === 2)) {
    scan.marks[char].push({ char, length: rest, at: end });
  } else {
    scan.lastContent = end - 1;
  }
}

/* a destination never holds a space; budget keeps it linear */
export function urlEnd(scan: InlineScan, text: string, from: number): UrlEnd {
  let depth = 0;

  for (let at = from; at < text.length; at += 1) {
    const char = text.charAt(at);

    scan.urlBudget -= 1;

    if (SPACE.test(char) || scan.urlBudget < 0) {
      return { kind: "not_url" };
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

/* at: index just past the run */
export type OpenMark = { char: string; length: number; at: number };

export type InlineScan = {
  marks: OpenMark[];
  brackets: number[];
  code: { ticks: number; at: number } | null;
  lastContent: number;
  pendingUrl: number;
};

const WORD = /[\p{L}\p{N}]/u;

const SPACE = /\s/;

export function runLength(text: string, at: number): number {
  let end = at;

  while (text.charAt(end) === text.charAt(at)) {
    end += 1;
  }

  return end - at;
}

function closeInnermost(scan: InlineScan, char: string, run: number): number {
  const index = scan.marks.findLastIndex((mark) => mark.char === char);
  const mark = scan.marks[index];

  if (mark === undefined) {
    return run;
  }

  const taken = Math.min(run, mark.length);
  const left = mark.length - taken;

  /* marks opened inside the closed span stay literal */
  scan.marks = scan.marks.slice(0, index);

  if (left > 0) {
    scan.marks.push({ ...mark, length: left });
  }

  return run - taken;
}

export function scanMarkRun(scan: InlineScan, text: string, at: number, run: number): void {
  const char = text.charAt(at);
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
    scan.marks.push({ char, length: rest, at: end });
  } else {
    scan.lastContent = end - 1;
  }
}

export type UrlEnd = { kind: "closed"; at: number } | { kind: "typing" } | { kind: "not_url" };

/* a destination never holds a space */
export function urlEnd(text: string, from: number): UrlEnd {
  let depth = 0;

  for (let at = from; at < text.length; at += 1) {
    const char = text.charAt(at);

    if (SPACE.test(char)) {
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

import {
  runLength,
  scanMarkRun,
  urlEnd,
  type InlineScan,
  type UrlEnd,
} from "./markdown-mend-marks.ts";

/* renders as the link text: safeLinkHref rejects it */
const PENDING_LINK = "]()";

const SPACE = /\s/;

const TASK_BOX = /^[ xX]$/;

function scanBackticks(scan: InlineScan, text: string, at: number): number {
  const run = runLength(text, at);

  if (scan.code === null) {
    scan.code = { ticks: run, at: at + run };
  } else if (scan.code.ticks === run) {
    scan.code = null;
  } else {
    scan.lastContent = at + run - 1;
  }

  return at + run;
}

function scanBracketClose(scan: InlineScan, text: string, at: number): number {
  const open = scan.brackets.pop();

  scan.lastContent = at;

  if (open === undefined) {
    return at + 1;
  }

  /* open marks inside finished link text stay literal */
  scan.marks = scan.marks.filter((mark) => mark.at < open);

  /* trailing [text] may still get a URL */
  const ending = at + 1 === text.length && !TASK_BOX.test(text.slice(open + 1, at));

  if (text.charAt(at + 1) !== "(" && !ending) {
    return at + 1;
  }

  const url: UrlEnd = ending ? { kind: "typing" } : urlEnd(text, at + 2);

  if (url.kind === "typing") {
    scan.pendingUrl = at;
    return text.length;
  }

  if (url.kind === "not_url") {
    return at + 1;
  }

  scan.lastContent = url.at;

  return url.at + 1;
}

function scanAt(scan: InlineScan, text: string, at: number): number {
  const char = text.charAt(at);

  if (scan.code === null && char === "\\") {
    if (at + 1 < text.length) {
      scan.lastContent = at + 1;
    }

    return at + 2;
  }

  if (char === "`") {
    return scanBackticks(scan, text, at);
  }

  if (scan.code !== null) {
    scan.lastContent = at;
    return at + 1;
  }

  if (char === "*" || char === "_" || char === "~") {
    const run = runLength(text, at);

    scanMarkRun(scan, text, at, run);

    return at + run;
  }

  if (char === "[") {
    scan.brackets.push(at);
  } else if (char === "]") {
    return scanBracketClose(scan, text, at);
  } else if (!SPACE.test(char)) {
    scan.lastContent = at;
  }

  return at + 1;
}

function scanInline(text: string): InlineScan {
  const scan: InlineScan = { marks: [], brackets: [], code: null, lastContent: -1, pendingUrl: -1 };
  let at = 0;

  while (at < text.length) {
    at = scanAt(scan, text, at);
  }

  return scan;
}

/* innermost first; an opener needs content after it */
function closersOf(scan: InlineScan, text: string): string {
  const pending: { at: number; text: string }[] = [];
  const followed = (at: number): boolean => scan.lastContent >= at;
  const bracket = scan.brackets.at(-1);

  if (scan.code !== null && followed(scan.code.at)) {
    pending.push({ at: scan.code.at, text: "`".repeat(scan.code.ticks) });
  }

  for (const mark of scan.marks) {
    if (followed(mark.at)) {
      pending.push({ at: mark.at, text: mark.char.repeat(mark.length) });
    }
  }

  if (bracket !== undefined && followed(bracket + 1)) {
    if (!TASK_BOX.test(text.slice(bracket + 1))) {
      pending.push({ at: bracket, text: PENDING_LINK });
    }
  }

  return pending
    .toSorted((left, right) => right.at - left.at)
    .map((closer) => closer.text)
    .join("");
}

/* null when nothing hangs open */
export function closeInline(text: string): string | null {
  const scan = scanInline(text);

  if (scan.pendingUrl !== -1) {
    const kept = text.slice(0, scan.pendingUrl);

    /* the partial URL never shows */
    return `${kept}${PENDING_LINK}${closersOf(scan, kept)}`;
  }

  const closers = closersOf(scan, text);

  if (closers === "") {
    return null;
  }

  /* a closer after a space would not close */
  const end = text.trimEnd().length;

  return `${text.slice(0, end)}${closers}${text.slice(end)}`;
}

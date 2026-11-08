import { targetEnd } from "./find-visible-target.ts";

const HIDING_MARKS = ["](", "```", "~~~", "]:"];

type Fence = { mark: string; len: number };

/* mirrors server find-visible.rs; counts must agree */
export function visibleText(source: string): string {
  if (!HIDING_MARKS.some((mark) => source.includes(mark))) {
    return source;
  }

  let out = "";
  let open: Fence | null = null;

  for (const line of source.split(/(?<=\n)/)) {
    if (open !== null) {
      open = closes(line, open) ? null : open;
      out += line;
      continue;
    }

    const fence = opens(line);

    if (fence !== null) {
      open = fence.fence;
      out += line.slice(0, fence.end) + line.slice(line.replace(/[\r\n]+$/, "").length);
    } else if (!isDefinition(line)) {
      out += stripLinks(line);
    }
  }

  return out;
}

function indented(line: string): string {
  const rest = line.replace(/^ +/, "");

  return line.length - rest.length <= 3 ? rest : "";
}

function runOf(text: string, mark: string): number {
  let len = 0;

  while (text[len] === mark) {
    len += 1;
  }

  return len;
}

/* backtick info holds no backtick */
function opens(line: string): { fence: Fence; end: number } | null {
  const rest = indented(line);
  const mark = rest[0];

  if (mark !== "`" && mark !== "~") {
    return null;
  }

  const len = runOf(rest, mark);

  if (len < 3 || (mark === "`" && rest.slice(len).includes("`"))) {
    return null;
  }

  return { fence: { mark, len }, end: line.length - rest.length + len };
}

function closes(line: string, fence: Fence): boolean {
  const rest = indented(line);
  const len = runOf(rest, fence.mark);

  return len >= fence.len && rest.slice(len).trim() === "";
}

/* [^id]: is a footnote body, shown */
function isDefinition(line: string): boolean {
  const rest = indented(line);

  if (!rest.startsWith("[")) {
    return false;
  }

  const split = rest.indexOf("]:");
  const id = rest.slice(1, split);

  return (
    split > 0 && !id.startsWith("^") && !id.includes("]") && rest.slice(split + 2).trim() !== ""
  );
}

function stripLinks(line: string): string {
  let out = "";
  let from = 0;
  let kept = 0;

  for (let found = line.indexOf("](", from); found >= 0; found = line.indexOf("](", from)) {
    const end = targetEnd(line, found + 2);

    if (end === null) {
      from = found + 2;
      continue;
    }

    out += line.slice(kept, imageStart(line, kept, found) ?? found + 1);
    kept = end;
    from = end;
  }

  return out + line.slice(kept);
}

function imageStart(line: string, floor: number, close: number): number | null {
  let depth = 0;

  for (let at = close - 1; at >= floor; at -= 1) {
    const c = line[at];

    if (c === "]") {
      depth += 1;
    } else if (c === "[" && depth > 0) {
      depth -= 1;
    } else if (c === "[") {
      return at > floor && line[at - 1] === "!" ? at - 1 : null;
    }
  }

  return null;
}

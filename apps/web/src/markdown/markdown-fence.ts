import type { CodeFence } from "./markdown-tree.ts";

const FENCE_OPEN = /^ {0,3}(`{3,}|~{3,})/;

/* list indent and quote markers */
const LINE_START = /^[ \t>]*/;

function bare(line: string): string {
  return line.replace(LINE_START, "").trimEnd();
}

function runOf(text: string, char: string): number {
  let end = 0;

  while (text.charAt(end) === char) {
    end += 1;
  }

  return end;
}

/* same character, at least as long, nothing after */
export function closesFence(line: string, fence: CodeFence): boolean {
  const body = bare(line);
  const run = runOf(body, fence.char);

  return run >= fence.length && run === body.length;
}

/* a line of fence characters that may still close */
export function fencePartial(line: string, fence: CodeFence): boolean {
  const body = bare(line);

  return body.length > 0 && runOf(body, fence.char) === body.length;
}

/* source: from the fence to the end of the text */
export function codeFence(source: string): CodeFence | null {
  const run = FENCE_OPEN.exec(source)?.[1] ?? "";
  const char = run.charAt(0);

  if (char !== "`" && char !== "~") {
    return null;
  }

  const open: CodeFence = { char, length: run.length, closed: false, partial: 0 };
  const trimmed = source.trimEnd();
  const closer = trimmed.slice(trimmed.lastIndexOf("\n") + 1);
  const newline = source.lastIndexOf("\n");
  const last = source.slice(newline + 1);

  if (trimmed.includes("\n") && closesFence(closer, open)) {
    return { ...open, closed: true };
  }

  return newline !== -1 && fencePartial(last, open)
    ? { ...open, partial: bare(last).length }
    : open;
}

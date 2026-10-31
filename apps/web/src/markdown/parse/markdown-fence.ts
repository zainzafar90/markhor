import { withoutContainer } from "./markdown-fence-container.ts";
import type { CodeFence, ContainerMark } from "./markdown-tree.ts";

const FENCE_OPEN = /^ {0,3}(`{3,}|~{3,})/;

const MAX_CLOSER_INDENT = 3;

/* null: the line cannot be a closer */
function bare(line: string, fence: CodeFence): string | null {
  const body = withoutContainer(line, fence.container);

  if (body === null || body.length - body.trimStart().length > MAX_CLOSER_INDENT) {
    return null;
  }

  return body.trim();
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
  const body = bare(line, fence);

  if (body === null) {
    return false;
  }

  const run = runOf(body, fence.char);

  return run >= fence.length && run === body.length;
}

/* fence characters only; may still close */
function partialLength(line: string, fence: CodeFence): number {
  const body = bare(line, fence);

  if (body === null || runOf(body, fence.char) !== body.length) {
    return 0;
  }

  return body.length;
}

export function fencePartial(line: string, fence: CodeFence): boolean {
  return partialLength(line, fence) > 0;
}

/* source runs from the fence to the end */
export function codeFence(source: string, container: ContainerMark[]): CodeFence | null {
  const run = FENCE_OPEN.exec(source)?.[1] ?? "";
  const char = run.charAt(0);

  if (char !== "`" && char !== "~") {
    return null;
  }

  const open: CodeFence = { char, length: run.length, closed: false, partial: 0, container };
  const trimmed = source.trimEnd();
  const closer = trimmed.slice(trimmed.lastIndexOf("\n") + 1);
  const newline = source.lastIndexOf("\n");

  if (trimmed.includes("\n") && closesFence(closer, open)) {
    return { ...open, closed: true };
  }

  return newline === -1
    ? open
    : { ...open, partial: partialLength(source.slice(newline + 1), open) };
}

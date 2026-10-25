import { codeText, type CodeLine, type MdBlock } from "./markdown-tree.ts";

type CodeBlock = Extract<MdBlock, { kind: "code" }>;

export type CodeEnd = { lead: string; fenceClosed: boolean };

const FENCE_LINE = /^\s*(?:`{3,}|~{3,})[ \t]*$/;

const FENCE_PARTIAL = /^\s*(?:`+|~+)$/;

const FENCE_RESUMED = /^[`~]+$/;

function linesWithTail(lines: readonly CodeLine[], tail: string): CodeLine[] {
  const [first = "", ...rest] = tail.split("\n");
  const last = lines.at(-1) ?? [];
  const joined: CodeLine = first ? [...last, { tone: null, text: first }] : last;

  return [
    ...lines.slice(0, -1),
    joined,
    ...rest.map((text) => (text ? [{ tone: null, text }] : [])),
  ];
}

/* text past a closing fence leaves the code */
function splitAtFence(tail: string): { inside: string; after: string | null } {
  const lines = tail.split("\n");
  /* the mend hid a half-typed fence this continues */
  const resumed = FENCE_RESUMED.test(lines[0] ?? "");
  const close = resumed ? 0 : lines.findIndex((line, index) => index > 0 && FENCE_LINE.test(line));

  if (close !== -1) {
    return { inside: lines.slice(0, close).join("\n"), after: lines.slice(close + 1).join("\n") };
  }

  const pending = lines.length > 1 && FENCE_PARTIAL.test(lines.at(-1) ?? "");

  return { inside: pending ? lines.slice(0, -1).join("\n") : tail, after: null };
}

/* a fence-only last line closes a non-empty block */
export function fenceClosedAt(parsed: string): boolean {
  const trimmed = parsed.trimEnd();

  return FENCE_LINE.test(trimmed.slice(trimmed.lastIndexOf("\n") + 1));
}

/* after: null while still inside the fence */
export function codeWithTail(
  block: CodeBlock,
  tail: string,
  context: CodeEnd,
): { block: CodeBlock; after: string | null } {
  const empty = codeText(block.lines) === "";

  if (context.fenceClosed && !empty) {
    return { block, after: tail };
  }

  const lineEnded = context.lead.endsWith("\n");
  /* the fence line is still typing its language */
  const body = empty && !lineEnded ? tail.slice(tail.indexOf("\n") + 1 || tail.length) : tail;
  /* the parse dropped the final newline */
  const { inside, after } = splitAtFence(lineEnded && !empty ? `\n${body}` : body);

  /* a final newline adds no line yet */
  const kept = inside.endsWith("\n") ? inside.slice(0, -1) : inside;

  return { block: { ...block, lines: linesWithTail(block.lines, kept) }, after };
}

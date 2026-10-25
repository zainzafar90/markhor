import { closesFence, fencePartial } from "./markdown-fence.ts";
import { codeText, type CodeFence, type CodeLine, type MdBlock } from "./markdown-tree.ts";

type CodeBlock = Extract<MdBlock, { kind: "code" }>;

export type CodeEnd = { lead: string; fence: CodeFence | null };

/* a blank or indent-only last line */
const OPEN_LINE = /\n[ \t]*$/;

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
function splitAtFence(
  tail: string,
  fence: CodeFence,
  empty: boolean,
): { inside: string; after: string | null } {
  const hidden = fence.char.repeat(fence.partial);
  /* the mend hid a half-typed closer this continues */
  const lines =
    hidden === "" ? tail.split("\n") : [...(empty ? [] : [""]), ...`${hidden}${tail}`.split("\n")];
  /* line 0 extends a parsed line unless empty */
  const from = empty ? 0 : 1;
  const close = lines.findIndex((line, index) => index >= from && closesFence(line, fence));

  if (close !== -1) {
    return { inside: lines.slice(0, close).join("\n"), after: lines.slice(close + 1).join("\n") };
  }

  const pending = lines.length > from && fencePartial(lines.at(-1) ?? "", fence);

  return { inside: (pending ? lines.slice(0, -1) : lines).join("\n"), after: null };
}

/* the parse drops an indent-only line inside a list */
function endsLine(block: CodeBlock, lead: string): boolean {
  const kept = codeText(block.lines.slice(-1)).trim() !== "";

  return lead.endsWith("\n") || (lead.includes("\n") && kept);
}

/* after: null while still inside the fence */
export function codeWithTail(
  block: CodeBlock,
  tail: string,
  context: CodeEnd,
): { block: CodeBlock; after: string | null } {
  const { fence } = context;
  const empty = codeText(block.lines) === "";

  if (fence?.closed === true && !empty) {
    return { block, after: tail };
  }

  const lineEnded = endsLine(block, context.lead);
  /* the fence line is still typing its language */
  const onOpener = empty && !lineEnded && (fence?.partial ?? 0) === 0;
  const body = onOpener ? tail.slice(tail.indexOf("\n") + 1 || tail.length) : tail;
  /* the parse dropped the final newline */
  const joined = lineEnded && !empty ? `\n${body}` : body;
  /* indented code ends without a fence */
  const { inside, after } =
    fence === null ? { inside: joined, after: null } : splitAtFence(joined, fence, empty);
  /* a final blank line adds no row yet */
  const kept = inside.replace(OPEN_LINE, "");

  return { block: { ...block, lines: linesWithTail(block.lines, kept) }, after };
}

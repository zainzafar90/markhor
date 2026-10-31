import { codeWithTail, type CodeEnd } from "./markdown-tail-code.ts";
import type { MdBlock, MdDocument } from "../parse/markdown-tree.ts";

const BLANK_LINE = /\n[ \t]*\n/;

const SPACE = /\s/;

const WORD = /[\p{L}\p{N}]/u;

const MARK_RUN = /[*_~`[\]]+/g;

const LINK = /!?\[([^\]\n]*)\]\([^)\s]*\)?/g;

/* underline, rule or delimiter row in progress */
const RULE_LINE = /^[ \t|:=-]*[-=][ \t|:=-]*$/gm;

/* the link text started before the tail */
const LINK_END = /\]\([^)\s]*\)?/g;

const OPEN_URL = /\](?:\([^)\s]*)?$/;

const URL_END = /[)\s]/;

/* the mend hides a pending link's URL */
type TailContext = CodeEnd & { inUrl: boolean };

function pastUrl(tail: string): string {
  const end = tail.search(URL_END);

  return end === -1 ? "" : tail.slice(tail.charAt(end) === ")" ? end + 1 : end);
}

/* never wider than the next parse: no shrink */
function withoutMarks(text: string): string {
  const unlinked = text.replace(LINK, "$1").replace(LINK_END, "").replace(RULE_LINE, "");

  return unlinked.replace(MARK_RUN, (run: string, at: number, whole: string) => {
    const intraword = WORD.test(whole.charAt(at - 1)) && WORD.test(whole.charAt(at + run.length));

    return intraword ? run : "";
  });
}

function paragraphOf(text: string): MdBlock[] {
  const shown = withoutMarks(text);

  if (shown.trim() === "") {
    return [];
  }

  return [{ kind: "paragraph", children: [{ kind: "text", text: shown }] }];
}

function blockWithTail(block: MdBlock, tail: string, context: TailContext): MdBlock[] | null {
  if (block.kind === "code") {
    const joined = codeWithTail(block, tail, context);

    return [joined.block, ...paragraphOf(joined.after ?? "")];
  }

  if (BLANK_LINE.test(context.lead)) {
    return null;
  }

  const shown = context.inUrl ? pastUrl(tail) : tail;
  const text = withoutMarks(`${context.lead}${shown}`);

  switch (block.kind) {
    case "paragraph": {
      return [{ ...block, children: [...block.children, { kind: "text", text }] }];
    }
    case "heading": {
      const [line = "", ...rest] = text.split("\n");
      const children = [...block.children, { kind: "text" as const, text: line }];

      return [{ ...block, children }, ...paragraphOf(rest.join("\n"))];
    }
    case "table": {
      /* rows wait for the next parse */
      return [block];
    }
    case "blockquote":
    case "callout": {
      return [{ ...block, children: joinTail(block.children, tail, context) }];
    }
    case "list": {
      const item = block.items.at(-1);

      if (!item) {
        return null;
      }

      const last = { ...item, children: joinTail(item.children, tail, context) };

      return [{ ...block, items: [...block.items.slice(0, -1), last] }];
    }
    default: {
      return null;
    }
  }
}

function joinTail(blocks: readonly MdBlock[], tail: string, context: TailContext): MdBlock[] {
  const last = blocks.at(-1);
  const joined = last ? blockWithTail(last, tail, context) : null;

  if (joined === null) {
    return [...blocks, ...paragraphOf(tail)];
  }

  return [...blocks.slice(0, -1), ...joined];
}

function trailingSpace(text: string): string {
  let start = text.length;

  while (start > 0 && SPACE.test(text.charAt(start - 1))) {
    start -= 1;
  }

  return text.slice(start);
}

/* unparsed streamed text joins the last block until reparsed */
export function withTail(doc: MdDocument, tail: string, parsed = ""): MdBlock[] {
  if (tail.length === 0) {
    return [...doc.blocks];
  }

  /* the parse trims this whitespace off the end */
  const lead = trailingSpace(parsed);

  const inUrl = OPEN_URL.test(parsed.slice(-2_048));

  return joinTail(doc.blocks, tail, { lead, fence: doc.fence, inUrl });
}

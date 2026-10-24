import type { CodeLine, MdBlock } from "./markdown-tree.ts";

function codeWithTail(lines: readonly CodeLine[], tail: string): CodeLine[] {
  const [first = "", ...rest] = tail.split("\n");
  const last = lines.at(-1) ?? [];
  const joined: CodeLine = first ? [...last, { tone: null, text: first }] : last;

  return [
    ...lines.slice(0, -1),
    joined,
    ...rest.map((text) => (text ? [{ tone: null, text }] : [])),
  ];
}

function blockWithTail(block: MdBlock, tail: string): MdBlock | null {
  switch (block.kind) {
    case "paragraph": {
      return { ...block, children: [...block.children, { kind: "text", text: tail }] };
    }
    case "code": {
      return { ...block, lines: codeWithTail(block.lines, tail) };
    }
    case "blockquote": {
      return { ...block, children: withTail(block.children, tail) };
    }
    case "list": {
      const item = block.items.at(-1);

      if (!item) {
        return null;
      }

      const last = { ...item, children: withTail(item.children, tail) };

      return { ...block, items: [...block.items.slice(0, -1), last] };
    }
    default: {
      return null;
    }
  }
}

/* unparsed streamed text joins the last block until reparsed */
export function withTail(blocks: readonly MdBlock[], tail: string): MdBlock[] {
  const last = blocks.at(-1);

  if (tail.length === 0) {
    return [...blocks];
  }

  const joined = last ? blockWithTail(last, tail) : null;

  if (joined === null) {
    return [...blocks, { kind: "paragraph", children: [{ kind: "text", text: tail }] }];
  }

  return [...blocks.slice(0, -1), joined];
}

import type { MdBlock, MdInline, MdListItem } from "./markdown-tree.ts";

/* text from other people: no automatic loads, no diagram engine */

function label(alt: string): MdInline {
  return { kind: "text", text: `Image: ${alt || "untitled"}` };
}

function webHref(raw: string): boolean {
  if (!URL.canParse(raw.trim())) {
    return false;
  }

  const { protocol } = new URL(raw.trim());

  return protocol === "http:" || protocol === "https:";
}

function untrustedInline(node: MdInline): MdInline[] {
  switch (node.kind) {
    case "local_image":
    case "data_image": {
      return [label(node.alt)];
    }
    case "link": {
      const children = untrustedInlines(node.children);

      return webHref(node.href) ? [{ ...node, children }] : children;
    }
    case "emphasis":
    case "strong":
    case "delete":
    case "html_tag": {
      return [{ ...node, children: untrustedInlines(node.children) }];
    }
    default: {
      return [node];
    }
  }
}

function untrustedInlines(nodes: readonly MdInline[]): MdInline[] {
  return nodes.flatMap(untrustedInline);
}

function untrustedItem(item: MdListItem): MdListItem {
  return { ...item, children: untrustedBlocks(item.children) };
}

function untrustedBlock(block: MdBlock): MdBlock {
  switch (block.kind) {
    case "diagram": {
      const lines = block.source.split("\n").map((text) => [{ tone: null, text }]);

      return { kind: "code", language: "mermaid", lines };
    }
    case "paragraph":
    case "heading": {
      return { ...block, children: untrustedInlines(block.children) };
    }
    case "list": {
      return { ...block, items: block.items.map(untrustedItem) };
    }
    case "blockquote":
    case "callout": {
      return { ...block, children: untrustedBlocks(block.children) };
    }
    case "details": {
      return {
        ...block,
        summary: untrustedInlines(block.summary),
        children: untrustedBlocks(block.children),
      };
    }
    case "footnotes": {
      return {
        ...block,
        items: block.items.map((item) => ({ ...item, children: untrustedBlocks(item.children) })),
      };
    }
    case "table": {
      return {
        ...block,
        head: block.head.map(untrustedInlines),
        rows: block.rows.map((row) => row.map(untrustedInlines)),
      };
    }
    default: {
      return block;
    }
  }
}

export function untrustedBlocks(blocks: readonly MdBlock[]): MdBlock[] {
  return blocks.map(untrustedBlock);
}

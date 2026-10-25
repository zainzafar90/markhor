import { fromMarkdown } from "mdast-util-from-markdown";
import { gfmFromMarkdown } from "mdast-util-gfm";
import { gfm } from "micromark-extension-gfm";

import { highlightLines } from "./markdown-highlight.ts";
import { safeImageHref, safeLinkHref } from "./markdown-href.ts";
import { leafFence, mendSource } from "./markdown-mend.ts";
import { plainText } from "./markdown-plain-text.ts";
import type { MdBlock, MdDocument, MdInline, MdListItem, TableAlign } from "./markdown-tree.ts";

type MdastRoot = ReturnType<typeof fromMarkdown>;

type MdastNode = MdastRoot["children"][number];

type MdastOf<K extends MdastNode["type"]> = Extract<MdastNode, { type: K }>;

export const MAX_SOURCE_CHARS = 200_000;

/* deeper nesting flattens to plain text */
export const MAX_DEPTH = 16;

function inlines(nodes: readonly MdastNode[], depth: number): MdInline[] {
  return nodes.flatMap((node) => inline(node, depth + 1));
}

function inline(node: MdastNode, depth: number): MdInline[] {
  if (depth > MAX_DEPTH) {
    return [{ kind: "text", text: plainText(node) }];
  }

  switch (node.type) {
    case "text":
    case "html": {
      return [{ kind: "text", text: node.value }];
    }
    case "inlineCode": {
      return [{ kind: "inline_code", text: node.value }];
    }
    case "emphasis":
    case "strong":
    case "delete": {
      return [{ kind: node.type, children: inlines(node.children, depth) }];
    }
    case "break": {
      return [{ kind: "break" }];
    }
    case "link": {
      const href = safeLinkHref(node.url);
      const children = inlines(node.children, depth);

      return href === null ? children : [{ kind: "link", href, children }];
    }
    case "image": {
      return [{ kind: "image", href: safeImageHref(node.url), alt: node.alt ?? "" }];
    }
    case "imageReference": {
      return [{ kind: "image", href: null, alt: node.alt ?? "" }];
    }
    case "footnoteReference": {
      return [{ kind: "text", text: `[^${node.identifier}]` }];
    }
    default: {
      return [{ kind: "text", text: plainText(node) }];
    }
  }
}

function listItem(node: MdastOf<"listItem">, depth: number): MdListItem {
  const checked = node.checked ?? null;
  let task: MdListItem["task"] = "none";

  if (checked !== null) {
    task = checked ? "checked" : "unchecked";
  }

  return { kind: "list_item", task, children: blocks(node.children, depth) };
}

function table(node: MdastOf<"table">, depth: number): MdBlock {
  const rows = node.children.map((row) =>
    row.children.map((cell) => inlines(cell.children, depth)),
  );
  const align: TableAlign[] = (node.align ?? []).map((value) => value ?? null);

  return { kind: "table", align, head: rows[0] ?? [], rows: rows.slice(1) };
}

function blocks(nodes: readonly MdastNode[], depth: number): MdBlock[] {
  return nodes.flatMap((node) => block(node, depth + 1));
}

function block(node: MdastNode, depth: number): MdBlock[] {
  if (depth > MAX_DEPTH) {
    return [{ kind: "paragraph", children: [{ kind: "text", text: plainText(node) }] }];
  }

  switch (node.type) {
    case "paragraph": {
      return [{ kind: "paragraph", children: inlines(node.children, depth) }];
    }
    case "heading": {
      return [{ kind: "heading", depth: node.depth, children: inlines(node.children, depth) }];
    }
    case "list": {
      const items = node.children.map((item) => listItem(item, depth));

      return [{ kind: "list", ordered: node.ordered === true, start: node.start ?? null, items }];
    }
    case "blockquote": {
      return [{ kind: "blockquote", children: blocks(node.children, depth) }];
    }
    case "code": {
      const language = node.lang ?? null;

      return [{ kind: "code", language, lines: highlightLines(node.value, language) }];
    }
    case "table": {
      return [table(node, depth)];
    }
    case "thematicBreak": {
      return [{ kind: "thematic_break" }];
    }
    case "definition": {
      return [];
    }
    case "footnoteDefinition": {
      return blocks(node.children, depth);
    }
    default: {
      return [{ kind: "paragraph", children: inline(node, depth) }];
    }
  }
}

function parseRoot(source: string): MdastRoot {
  return fromMarkdown(source, { extensions: [gfm()], mdastExtensions: [gfmFromMarkdown()] });
}

type Shown = Pick<MdDocument, "blocks" | "fence">;

function mendedDocument(root: MdastRoot, source: string): Shown {
  const fence = leafFence(root, source);
  const mended = mendSource(root, source);

  if (mended === null) {
    return { blocks: blocks(root.children, 0), fence };
  }

  /* references resolve against the whole text */
  const whole = root.children.some((node) => node.type === "definition");
  const text = whole ? source.slice(0, mended.start) + mended.text : mended.text;
  const before = whole ? [] : root.children.slice(0, -1);
  const reparsed = parseRoot(text);
  const last =
    reparsed.children.length > 0
      ? leafFence(reparsed, text)
      : leafFence({ ...root, children: before }, source.slice(0, mended.start));
  /* only the unmended text shows a hidden closer */
  const shown = fence !== null && fence.partial > 0 ? fence : last;

  return { blocks: [...blocks(before, 0), ...blocks(reparsed.children, 0)], fence: shown };
}

/* pure; mends only while the block streams */
export function parseMarkdown(source: string, streaming: boolean): MdDocument {
  const kept = source.slice(0, MAX_SOURCE_CHARS);
  const root = parseRoot(kept);
  const omitted = source.length - kept.length;

  if (!streaming) {
    return { blocks: blocks(root.children, 0), omitted, fence: leafFence(root, kept) };
  }

  return { ...mendedDocument(root, kept), omitted };
}

import { fromMarkdown } from "mdast-util-from-markdown";
import { gfmFromMarkdown } from "mdast-util-gfm";
import { gfm } from "micromark-extension-gfm";

import { highlightLines } from "./markdown-highlight.ts";
import { safeImageHref, safeLinkHref } from "./markdown-href.ts";
import { mendTail } from "./markdown-mend.ts";
import type { MdBlock, MdDocument, MdInline, MdListItem, TableAlign } from "./markdown-tree.ts";

type MdastRoot = ReturnType<typeof fromMarkdown>;

type MdastNode = MdastRoot["children"][number];

type MdastOf<K extends MdastNode["type"]> = Extract<MdastNode, { type: K }>;

export const MAX_SOURCE_CHARS = 200_000;

/* deeper nesting flattens to plain text */
export const MAX_DEPTH = 16;

/* iterative so hostile nesting cannot overflow */
function plainText(root: MdastNode): string {
  const parts: string[] = [];
  const stack: MdastNode[] = [root];

  while (stack.length > 0) {
    const node = stack.pop();

    if (!node) {
      break;
    }

    if ("value" in node) {
      parts.push(node.value);
    } else if (node.type === "image") {
      parts.push(node.alt ?? "");
    } else if ("children" in node) {
      for (let index = node.children.length - 1; index >= 0; index -= 1) {
        const child = node.children[index];

        if (child) {
          stack.push(child);
        }
      }
    }
  }

  return parts.join("");
}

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

/* only the last block may be half-written */
function mendedBlocks(root: MdastRoot, source: string): MdBlock[] {
  const last = root.children.at(-1);
  const start = last?.position?.start.offset ?? -1;
  const mended = last && start >= 0 ? mendTail(source.slice(start), last.type) : null;

  if (mended === null) {
    return blocks(root.children, 0);
  }

  /* references resolve against the whole text */
  if (root.children.some((node) => node.type === "definition")) {
    return blocks(parseRoot(source.slice(0, start) + mended).children, 0);
  }

  return [...blocks(root.children.slice(0, -1), 0), ...blocks(parseRoot(mended).children, 0)];
}

/* pure: runs in the worker and in node tests */
export function parseMarkdown(source: string): MdDocument {
  const kept = source.slice(0, MAX_SOURCE_CHARS);

  return { blocks: mendedBlocks(parseRoot(kept), kept), omitted: source.length - kept.length };
}

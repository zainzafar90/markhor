import { highlightLines } from "../code/markdown-highlight.ts";
import {
  parseRoot,
  type MdastNode,
  type MdastOf,
  type ParseContext,
} from "./markdown-parse-context.ts";
import { inline, inlines, MAX_DEPTH } from "./markdown-parse-inline.ts";
import { plainText } from "./markdown-plain-text.ts";
import type { MdBlock, MdInline, MdListItem, TableAlign } from "./markdown-tree.ts";
import { calloutOf } from "../rich/rich-callout.ts";
import { fenceTitle } from "../code/rich-code-info.ts";
import { detailsAt, type DetailsMatch } from "../rich/rich-details.ts";
import { restoreMath } from "../math/rich-math-scan.ts";

function listItem(node: MdastOf<"listItem">, context: ParseContext, depth: number): MdListItem {
  const checked = node.checked ?? null;
  let task: MdListItem["task"] = "none";

  if (checked !== null) {
    task = checked ? "checked" : "unchecked";
  }

  return { kind: "list_item", task, children: blocks(node.children, context, depth) };
}

function table(node: MdastOf<"table">, context: ParseContext, depth: number): MdBlock {
  const rows = node.children.map((row) =>
    row.children.map((cell) => inlines(cell.children, context, depth)),
  );
  const align: TableAlign[] = (node.align ?? []).map((value) => value ?? null);

  return { kind: "table", align, head: rows[0] ?? [], rows: rows.slice(1) };
}

/* closed mermaid or math fence leaves code */
function codeBlock(node: MdastOf<"code">, context: ParseContext): MdBlock {
  const language = node.lang ?? null;
  const value = restoreMath(node.value, context.math);
  const settled = node !== context.openCode;

  if (settled && language === "mermaid") {
    return { kind: "diagram", source: value };
  }

  if (settled && language === "math" && value.trim() !== "") {
    return { kind: "math", tex: value.trim() };
  }

  const title = fenceTitle(node.meta);

  return {
    kind: "code",
    language,
    lines: highlightLines(value, language),
    ...(title !== null && { title }),
  };
}

function paragraph(node: MdastOf<"paragraph">, context: ParseContext, depth: number): MdBlock {
  const children = inlines(node.children, context, depth);
  const [only] = children;

  if (children.length === 1 && only?.kind === "math" && only.display) {
    return { kind: "math", tex: only.tex };
  }

  return { kind: "paragraph", children };
}

function summaryOf(source: string, context: ParseContext, depth: number): MdInline[] {
  const first = source === "" ? undefined : parseRoot(source).children[0];

  if (first?.type !== "paragraph") {
    return [{ kind: "text", text: "Details" }];
  }

  return inlines(first.children, context, depth);
}

function detailsBlock(found: DetailsMatch, context: ParseContext, depth: number): MdBlock {
  return {
    kind: "details",
    summary: summaryOf(found.summary, context, depth),
    children: blocks(found.inner, context, depth),
  };
}

export function blocks(
  nodes: readonly MdastNode[],
  context: ParseContext,
  depth: number,
): MdBlock[] {
  const result: MdBlock[] = [];
  let index = 0;

  while (index < nodes.length) {
    const found = detailsAt(nodes, index);
    const node = nodes[index];

    if (found !== null && depth < MAX_DEPTH) {
      result.push(detailsBlock(found, context, depth + 1));
      index = found.next;
      continue;
    }

    if (node !== undefined) {
      result.push(...block(node, context, depth + 1));
    }

    index += 1;
  }

  return result;
}

function block(node: MdastNode, context: ParseContext, depth: number): MdBlock[] {
  if (depth > MAX_DEPTH) {
    const text = restoreMath(plainText(node), context.math);

    return [{ kind: "paragraph", children: [{ kind: "text", text }] }];
  }

  switch (node.type) {
    case "paragraph": {
      return [paragraph(node, context, depth)];
    }
    case "heading": {
      return [
        { kind: "heading", depth: node.depth, children: inlines(node.children, context, depth) },
      ];
    }
    case "list": {
      const items = node.children.map((item) => listItem(item, context, depth));

      return [{ kind: "list", ordered: node.ordered === true, start: node.start ?? null, items }];
    }
    case "blockquote": {
      const callout = calloutOf(node);

      if (callout !== null) {
        return [
          {
            kind: "callout",
            variant: callout.variant,
            children: blocks(callout.children, context, depth),
          },
        ];
      }

      return [{ kind: "blockquote", children: blocks(node.children, context, depth) }];
    }
    case "code": {
      return [codeBlock(node, context)];
    }
    case "table": {
      return [table(node, context, depth)];
    }
    case "thematicBreak": {
      return [{ kind: "thematic_break" }];
    }
    case "definition": {
      return [];
    }
    case "footnoteDefinition": {
      context.definitions.set(node.identifier, blocks(node.children, context, depth));

      return [];
    }
    default: {
      return [{ kind: "paragraph", children: inline(node, context, depth) }];
    }
  }
}

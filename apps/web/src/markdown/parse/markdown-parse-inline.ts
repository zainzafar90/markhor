import { safeLinkHref } from "./markdown-href.ts";
import type { MdastNode, ParseContext } from "./markdown-parse-context.ts";
import { plainText } from "./markdown-plain-text.ts";
import type { MdInline } from "./markdown-tree.ts";
import { inlineHtmlAt } from "../rich/rich-html-inline.ts";
import { imageNode } from "../blocks/rich-image-target.ts";
import { restoreMath, splitMathMarks } from "../math/rich-math-scan.ts";

/* deeper nesting flattens to plain text */
export const MAX_DEPTH = 16;

function textNodes(value: string, context: ParseContext): MdInline[] {
  return splitMathMarks(value, context.math).map((part): MdInline => {
    if (typeof part === "string") {
      return { kind: "text", text: part };
    }

    return { kind: "math", tex: part.tex, display: part.display };
  });
}

function footnoteRef(id: string, context: ParseContext): MdInline {
  if (!context.notes.includes(id)) {
    context.notes.push(id);
  }

  return { kind: "footnote_ref", number: context.notes.indexOf(id) + 1, id };
}

export function inlines(
  nodes: readonly MdastNode[],
  context: ParseContext,
  depth: number,
): MdInline[] {
  const result: MdInline[] = [];
  let index = 0;

  while (index < nodes.length) {
    const node = nodes[index];
    const html = inlineHtmlAt(nodes, index);

    if (node === undefined) {
      break;
    }

    if (html?.kind === "pair") {
      const children = inlines(nodes.slice(index + 1, html.close), context, depth + 1);

      result.push({ kind: "html_tag", tag: html.tag, children });
      index = html.close + 1;
      continue;
    }

    if (html?.kind === "break") {
      result.push({ kind: "break" });
    } else {
      result.push(...inline(node, context, depth + 1));
    }

    index += 1;
  }

  return result;
}

export function inline(node: MdastNode, context: ParseContext, depth: number): MdInline[] {
  if (depth > MAX_DEPTH) {
    return [{ kind: "text", text: restoreMath(plainText(node), context.math) }];
  }

  switch (node.type) {
    case "text": {
      return textNodes(node.value, context);
    }
    case "html": {
      return [{ kind: "text", text: restoreMath(node.value, context.math) }];
    }
    case "inlineCode": {
      return [{ kind: "inline_code", text: restoreMath(node.value, context.math) }];
    }
    case "emphasis":
    case "strong":
    case "delete": {
      return [{ kind: node.type, children: inlines(node.children, context, depth) }];
    }
    case "break": {
      return [{ kind: "break" }];
    }
    case "link": {
      const href = safeLinkHref(restoreMath(node.url, context.math));
      const children = inlines(node.children, context, depth);

      return href === null ? children : [{ kind: "link", href, children }];
    }
    case "image": {
      const alt = restoreMath(node.alt ?? "", context.math);

      return [imageNode(restoreMath(node.url, context.math), alt)];
    }
    case "imageReference": {
      return [{ kind: "image", href: null, alt: restoreMath(node.alt ?? "", context.math) }];
    }
    case "footnoteReference": {
      return [footnoteRef(node.identifier, context)];
    }
    default: {
      return [{ kind: "text", text: restoreMath(plainText(node), context.math) }];
    }
  }
}

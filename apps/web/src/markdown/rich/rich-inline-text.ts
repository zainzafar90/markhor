import type { MdInline } from "../parse/markdown-tree.ts";

export function inlinePlain(nodes: readonly MdInline[]): string {
  return nodes.map(plainOf).join("");
}

function plainOf(node: MdInline): string {
  switch (node.kind) {
    case "text":
    case "inline_code": {
      return node.text;
    }
    case "math": {
      return node.tex;
    }
    case "break": {
      return "\n";
    }
    case "image":
    case "local_image":
    case "data_image": {
      return node.alt;
    }
    case "footnote_ref": {
      return `[${node.number}]`;
    }
    case "emphasis":
    case "strong":
    case "delete":
    case "link":
    case "html_tag": {
      return inlinePlain(node.children);
    }
  }
}

function codeSpan(text: string): string {
  const fence = text.includes("`") ? "``" : "`";

  return `${fence}${text}${fence}`;
}

export function inlineMarkdown(nodes: readonly MdInline[]): string {
  return nodes.map(markdownOf).join("");
}

function markdownOf(node: MdInline): string {
  switch (node.kind) {
    case "text": {
      return node.text
        .replaceAll("&", "&amp;")
        .replace(/[\\`*_~|<>]/g, "\\$&")
        .replaceAll("[", "&#91;")
        .replaceAll("]", "&#93;");
    }
    case "inline_code": {
      return codeSpan(node.text.replaceAll("|", "\\|"));
    }
    case "emphasis": {
      return `*${inlineMarkdown(node.children)}*`;
    }
    case "strong": {
      return `**${inlineMarkdown(node.children)}**`;
    }
    case "delete": {
      return `~~${inlineMarkdown(node.children)}~~`;
    }
    case "link": {
      return `[${inlineMarkdown(node.children)}](${node.href})`;
    }
    case "image": {
      return node.href === null ? node.alt : `![${node.alt}](${node.href})`;
    }
    case "local_image": {
      return `![${node.alt}](${node.path})`;
    }
    case "data_image": {
      return `![${node.alt}](${node.href})`;
    }
    case "math": {
      return node.display ? `$$${node.tex}$$` : `\\(${node.tex}\\)`;
    }
    case "html_tag": {
      return `<${node.tag}>${inlineMarkdown(node.children)}</${node.tag}>`;
    }
    case "footnote_ref": {
      return `[^${node.id}]`;
    }
    case "break": {
      return "<br>";
    }
  }
}

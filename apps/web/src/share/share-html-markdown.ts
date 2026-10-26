import { safeLinkHref } from "../markdown/markdown-href.ts";
import {
  codeText,
  type MdBlock,
  type MdInline,
  type MdListItem,
} from "../markdown/markdown-tree.ts";
import { escapeHtml, escapeText } from "./share-html-escape.ts";

/* markup comes only from this table; text and attributes are escaped */
function inline(node: MdInline): string {
  switch (node.kind) {
    case "text": {
      return escapeText(node.text);
    }
    case "emphasis": {
      return `<em>${inlines(node.children)}</em>`;
    }
    case "strong": {
      return `<strong>${inlines(node.children)}</strong>`;
    }
    case "delete": {
      return `<del>${inlines(node.children)}</del>`;
    }
    case "inline_code": {
      return `<code>${escapeText(node.text)}</code>`;
    }
    case "link": {
      const href = safeLinkHref(node.href);

      return href === null
        ? inlines(node.children)
        : `<a href="${escapeHtml(href)}" rel="noopener noreferrer">${inlines(node.children)}</a>`;
    }
    case "image":
    case "local_image":
    case "data_image": {
      return escapeText(`Image: ${node.alt || "untitled"}`);
    }
    case "math": {
      return `<code>${escapeText(node.tex)}</code>`;
    }
    case "html_tag": {
      return `<${node.tag}>${inlines(node.children)}</${node.tag}>`;
    }
    case "footnote_ref": {
      return `<sup>${node.number}</sup>`;
    }
    case "break": {
      return "<br>";
    }
  }
}

function inlines(nodes: readonly MdInline[]): string {
  return nodes.map(inline).join("");
}

function item(entry: MdListItem): string {
  const mark = { none: "", checked: "☑ ", unchecked: "☐ " }[entry.task];

  return `<li>${mark}${blocksHtml(entry.children)}</li>`;
}

function cell(tag: "th" | "td", content: readonly MdInline[], align: string | null): string {
  const mark = align === null ? "" : ` class="a-${align}"`;

  return `<${tag}${mark}>${inlines(content)}</${tag}>`;
}

function table(block: Extract<MdBlock, { kind: "table" }>): string {
  const head = block.head.map((content, at) => cell("th", content, block.align[at] ?? null));
  const rows = block.rows.map(
    (row) =>
      `<tr>${row.map((content, at) => cell("td", content, block.align[at] ?? null)).join("")}</tr>`,
  );

  return `<table><thead><tr>${head.join("")}</tr></thead><tbody>${rows.join("")}</tbody></table>`;
}

function code(block: Extract<MdBlock, { kind: "code" }>): string {
  const language = block.language === null ? "" : ` data-language="${escapeHtml(block.language)}"`;

  return `<pre class="code"${language}><code>${escapeText(codeText(block.lines))}</code></pre>`;
}

function block(node: MdBlock): string {
  switch (node.kind) {
    case "paragraph": {
      return `<p>${inlines(node.children)}</p>`;
    }
    case "heading": {
      const level = Math.min(node.depth + 2, 6);

      return `<h${level}>${inlines(node.children)}</h${level}>`;
    }
    case "list": {
      const tag = node.ordered ? "ol" : "ul";
      const start =
        node.ordered && node.start !== null && node.start !== 1 ? ` start="${node.start}"` : "";

      return `<${tag}${start}>${node.items.map(item).join("")}</${tag}>`;
    }
    case "blockquote": {
      return `<blockquote>${blocksHtml(node.children)}</blockquote>`;
    }
    case "code": {
      return code(node);
    }
    case "diagram": {
      return `<pre class="code" data-language="mermaid"><code>${escapeText(node.source)}</code></pre>`;
    }
    case "math": {
      return `<pre class="code" data-language="math"><code>${escapeText(node.tex)}</code></pre>`;
    }
    case "callout": {
      return `<aside class="callout ${node.variant}">${blocksHtml(node.children)}</aside>`;
    }
    case "details": {
      return `<details><summary>${inlines(node.summary)}</summary>${blocksHtml(node.children)}</details>`;
    }
    case "footnotes": {
      const notes = node.items.map((note) => `<li>${blocksHtml(note.children)}</li>`);

      return `<ol class="footnotes">${notes.join("")}</ol>`;
    }
    case "table": {
      return table(node);
    }
    case "thematic_break": {
      return "<hr>";
    }
  }
}

export function blocksHtml(nodes: readonly MdBlock[]): string {
  return nodes.map(block).join("\n");
}

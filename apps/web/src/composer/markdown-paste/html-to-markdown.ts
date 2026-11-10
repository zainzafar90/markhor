import {
  codeBlock,
  inlineCode,
  link,
  outsideFences,
  tidy,
  wrapMarker,
  type Element,
} from "./markdown-text.ts";
import { textOf, type PasteNode } from "./paste-node.ts";

const SKIPPED = new Set([
  "script",
  "style",
  "template",
  "button",
  "svg",
  "head",
  "meta",
  "title",
  "iframe",
  "object",
  "img",
]);
function cell(node: Element): string {
  return serialize(node.children).replace(/\n+/g, " ").replaceAll("|", "\\|").trim();
}

const ALIGN_RULE: Record<string, string> = { center: ":---:", right: "---:" };

function table(node: Element): string {
  const rows = flatten(node.children, "tr").map((row) =>
    row.children.filter((c): c is Element => c.kind === "element" && /^t[hd]$/.test(c.tag)),
  );
  const lines = rows
    .filter((cells) => cells.length > 0)
    .map((cells) => `| ${cells.map(cell).join(" | ")} |`);

  if (lines.length === 0) {
    return "";
  }

  const first = rows.find((cells) => cells.length > 0) ?? [];
  const rule = `| ${first.map((c) => ALIGN_RULE[c.attrs.align ?? ""] ?? "---").join(" | ")} |`;

  return `${[lines[0], rule, ...lines.slice(1)].join("\n")}\n\n`;
}

function flatten(nodes: PasteNode[], tag: string): Element[] {
  return nodes.flatMap((node) => {
    if (node.kind !== "element") {
      return [];
    }

    return node.tag === tag ? [node] : flatten(node.children, tag);
  });
}

function listItem(item: Element, bullet: string): string {
  const task = item.children.find((c) => c.kind === "element" && c.tag === "input");
  const box =
    task?.kind === "element" && task.attrs.type === "checkbox"
      ? `[${"checked" in task.attrs ? "x" : " "}] `
      : "";
  const loose = item.children.some((c) => c.kind === "element" && c.tag === "p");
  const body = outsideFences(serialize(item.children).trim(), (prose) =>
    prose.replace(loose ? /\n{3,}/g : /\n{2,}/g, loose ? "\n\n" : "\n"),
  );
  const [first = "", ...rest] = body.split("\n");
  const indent = " ".repeat(bullet.length);

  return [
    `${bullet}${box}${first}`,
    ...rest.map((line) => (line ? `${indent}${line}` : line)),
  ].join("\n");
}

function list(node: Element): string {
  const ordered = node.tag === "ol";
  const start = Number.parseInt(node.attrs.start ?? "1", 10) || 1;
  const items = node.children.filter((c): c is Element => c.kind === "element" && c.tag === "li");

  return items.length === 0
    ? ""
    : `\n${items.map((item, i) => listItem(item, ordered ? `${start + i}. ` : "- ")).join("\n")}\n\n`;
}

function quote(node: Element): string {
  const body = tidy(serialize(node.children));

  return body === ""
    ? ""
    : `${body
        .split("\n")
        .map((line) => (line ? `> ${line}` : ">"))
        .join("\n")}\n\n`;
}

function element(node: Element): string {
  const level = /^h([1-6])$/.exec(node.tag)?.[1];
  const inner = (): string => serialize(node.children);

  if (SKIPPED.has(node.tag)) {
    return "";
  }

  if (level) {
    return `${"#".repeat(Number(level))} ${inner().trim()}\n\n`;
  }

  switch (node.tag) {
    case "br":
      return "\n";
    case "hr":
      return "---\n\n";
    case "p":
      return `${inner().trim()}\n\n`;
    case "pre":
      return codeBlock(node);
    case "code":
      return inlineCode(textOf(node));
    case "strong":
    case "b":
      return wrapMarker(inner(), "**");
    case "em":
    case "i":
      return wrapMarker(inner(), "*");
    case "del":
    case "s":
      return wrapMarker(inner(), "~~");
    case "a":
      return link(node, inner());
    case "ul":
    case "ol":
      return list(node);
    case "blockquote":
      return quote(node);
    case "table":
      return table(node);
    case "div":
    case "section":
    case "article": {
      const content = inner();

      return content && !content.endsWith("\n") ? `${content}\n` : content;
    }
    default:
      return inner();
  }
}

function serialize(nodes: PasteNode[]): string {
  return nodes
    .map((node) => (node.kind === "text" ? node.text.replace(/[ \t\r\n\f]+/g, " ") : element(node)))
    .join("");
}

export function htmlToMarkdown(nodes: PasteNode[]): string {
  return tidy(serialize(nodes));
}

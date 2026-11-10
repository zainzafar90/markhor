import { textOf, type PasteNode } from "./paste-node.ts";

export type Element = Extract<PasteNode, { kind: "element" }>;

const SAFE_LINK = /^(https?:\/\/|mailto:)/i;

function keepFence(part: string, index: number): string {
  return index % 3 === 1 ? part : "";
}

export function outsideFences(markdown: string, edit: (prose: string) => string): string {
  return markdown
    .split(/((`{3,})[\s\S]*?(?:\2|$))/)
    .map((part, index) => (index % 3 === 0 ? edit(part) : keepFence(part, index)))
    .join("");
}

export function tidy(markdown: string): string {
  return outsideFences(markdown, (prose) =>
    prose.replace(/[ \t]+(?=\n)/g, "").replace(/\n{3,}/g, "\n\n"),
  ).trim();
}

export function wrapMarker(content: string, marker: string): string {
  const match = /^(\s*)([\s\S]*?)(\s*)$/.exec(content);

  return match?.[2] ? `${match[1]}${marker}${match[2]}${marker}${match[3]}` : content;
}

function longestRun(text: string, pattern: RegExp): number {
  return Math.max(0, ...(text.match(pattern) ?? []).map((run) => run.length));
}

export function inlineCode(code: string): string {
  const run = longestRun(code, /`+/g);
  const fence = "`".repeat(run + 1);
  const pad = code.startsWith("`") || code.endsWith("`") ? " " : "";

  return `${fence}${pad}${code}${pad}${fence}`;
}

export function codeBlock(pre: Element): string {
  const code = pre.children.find((child) => child.kind === "element" && child.tag === "code");
  const classes = code?.kind === "element" ? (code.attrs.class ?? "") : "";
  const declared = pre.attrs["data-language"] ?? /(?:^|\s)language-([\w+#.-]+)/.exec(classes)?.[1];
  const language = declared && declared !== "text" ? declared : "";
  const source = textOf(pre).replace(/\n$/, "");
  const fence = "`".repeat(Math.max(3, longestRun(source, /`{3,}/g) + 1));

  return `${fence}${language}\n${source}\n${fence}\n\n`;
}

export function link(anchor: Element, content: string): string {
  const href = anchor.attrs.href ?? "";
  const label = content.trim();

  if (!SAFE_LINK.test(href) || href.includes(")") || label === "") {
    return content;
  }

  return label === href ? href : `[${label}](${href})`;
}

import type { MdastNode } from "./markdown-parse-context.ts";
import type { HtmlTag } from "./markdown-tree.ts";

/* a hostile reply cannot make pairing quadratic */
const PAIR_WINDOW = 64;

const OPEN = /^<(kbd|sub|sup)>$/i;

const BREAK = /^<br\s*\/?>$/i;

export type InlineHtml = { kind: "break" } | { kind: "pair"; tag: HtmlTag; close: number };

function tagOf(name: string): HtmlTag | null {
  const lower = name.toLowerCase();

  return lower === "kbd" || lower === "sub" || lower === "sup" ? lower : null;
}

/* exact tags only: no attributes, and a pair needs its closer */
export function inlineHtmlAt(nodes: readonly MdastNode[], index: number): InlineHtml | null {
  const node = nodes[index];

  if (node?.type !== "html") {
    return null;
  }

  const value = node.value.trim();

  if (BREAK.test(value)) {
    return { kind: "break" };
  }

  const tag = tagOf(OPEN.exec(value)?.[1] ?? "");

  if (tag === null) {
    return null;
  }

  const end = Math.min(nodes.length, index + 1 + PAIR_WINDOW);

  for (let at = index + 1; at < end; at += 1) {
    const candidate = nodes[at];

    if (candidate?.type === "html" && candidate.value.trim().toLowerCase() === `</${tag}>`) {
      return { kind: "pair", tag, close: at };
    }
  }

  return null;
}

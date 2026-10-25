import type { fromMarkdown } from "mdast-util-from-markdown";

import { closeInline } from "./markdown-mend-inline.ts";

type MdastRoot = ReturnType<typeof fromMarkdown>;

type MdastNode = MdastRoot["children"][number];

export type Mended = { start: number; text: string };

const CONTAINERS: ReadonlySet<string> = new Set(["list", "listItem", "blockquote"]);

const BLANK_LINE = /\n[ \t]*\n/;

const FENCE_OPEN = /^ {0,3}(`{3,}|~{3,})/;

const FENCE_START = /^ {0,3}(?:`{1,2}|~{1,2})$/;

const SETEXT_PARTIAL = /^ {0,3}(?:-{1,2}|={1,2})$/;

const DELIMITER_PARTIAL = /^ {0,3}\|[|:\- \t]*$/;

/* breaks the setext reading without showing anything */
const ZERO_WIDTH_SPACE = String.fromCharCode(0x200b);

/* a half-typed closing fence never shows as code */
function mendFence(source: string): string | null {
  const fence = FENCE_OPEN.exec(source)?.[1];
  const newline = source.lastIndexOf("\n");

  if (fence === undefined || newline === -1) {
    return null;
  }

  const last = source.slice(newline + 1).trim();
  const partial = [...last].every((char) => char === fence.charAt(0));

  return last.length > 0 && last.length < fence.length && partial ? source.slice(0, newline) : null;
}

/* one or two backticks may be opening a fence */
function mendFenceStart(source: string): string | null {
  const newline = source.lastIndexOf("\n");

  return FENCE_START.test(source.slice(newline + 1)) ? source.slice(0, Math.max(newline, 0)) : null;
}

function cellCount(row: string): number {
  return row.trim().replace(/^\|/, "").replace(/\|$/, "").split("|").length;
}

/* a partial delimiter row shows the table early */
function mendTable(source: string): string | null {
  const lines = source.split("\n");
  const partial = lines.at(-1) ?? "";
  const head = lines.at(-2) ?? "";

  if (lines.length < 2 || !head.includes("|") || !DELIMITER_PARTIAL.test(partial)) {
    return null;
  }

  const indent = partial.slice(0, partial.indexOf("|"));

  return [...lines.slice(0, -1), `${indent}${"| --- ".repeat(cellCount(head))}|`].join("\n");
}

/* "text\n-" usually starts a list, not a heading */
function setextAt(source: string): number {
  const newline = source.lastIndexOf("\n");
  const above = source.slice(0, newline).split("\n").at(-1) ?? "";

  if (newline === -1 || above.trim() === "") {
    return -1;
  }

  return SETEXT_PARTIAL.test(source.slice(newline + 1)) ? newline : -1;
}

function mendText(source: string, setext: boolean): string | null {
  const newline = setext ? setextAt(source) : -1;

  if (newline === -1) {
    return closeInline(source);
  }

  const above = source.slice(0, newline);

  return `${closeInline(above) ?? above}${source.slice(newline)}${ZERO_WIDTH_SPACE}`;
}

/* the last leaf block's source; null when nothing hangs */
export function mendTail(source: string, kind: string): string | null {
  switch (kind) {
    case "code": {
      return mendFence(source);
    }
    case "paragraph": {
      return mendFenceStart(source) ?? mendTable(source) ?? mendText(source, false);
    }
    case "heading": {
      return mendText(source, true);
    }
    default: {
      return null;
    }
  }
}

/* only the deepest last block can still be typing */
function lastLeaf(root: MdastRoot): MdastNode | undefined {
  let node = root.children.at(-1);

  while (node !== undefined && CONTAINERS.has(node.type) && "children" in node) {
    const child = node.children.at(-1);

    if (child === undefined) {
      return node;
    }

    node = child;
  }

  return node;
}

/* start: where the last top-level block begins */
export function mendSource(root: MdastRoot, source: string): Mended | null {
  const top = root.children.at(-1)?.position?.start.offset;
  const leaf = lastLeaf(root);
  const start = leaf?.position?.start.offset;
  const end = leaf?.position?.end.offset;

  if (leaf === undefined || top === undefined || start === undefined || end === undefined) {
    return null;
  }

  if (leaf.type !== "code" && BLANK_LINE.test(source.slice(end))) {
    return null;
  }

  const mended = mendTail(source.slice(start), leaf.type);

  return mended === null ? null : { start: top, text: `${source.slice(top, start)}${mended}` };
}

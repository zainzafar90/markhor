import type { fromMarkdown } from "mdast-util-from-markdown";

import type { ContainerMark } from "./markdown-tree.ts";

type MdastRoot = ReturnType<typeof fromMarkdown>;

type MdastNode = MdastRoot["children"][number];

const CONTAINERS: ReadonlySet<string> = new Set(["list", "listItem", "blockquote"]);

const LIST_MARKER = /^(?:[-+*]|\d{1,9}[.)])( {0,5})/;

const QUOTE_MARKER = /^ {0,3}>/;

/* root down to the deepest last block */
export function leafPath(root: MdastRoot): MdastNode[] {
  const path: MdastNode[] = [];
  let node = root.children.at(-1);

  while (node !== undefined) {
    path.push(node);
    node = CONTAINERS.has(node.type) && "children" in node ? node.children.at(-1) : undefined;
  }

  return path;
}

/* CommonMark: 1-4 spaces join the marker, else one */
function itemWidth(source: string, offset: number): number {
  const match = LIST_MARKER.exec(source.slice(offset, offset + 16));
  const marker = match?.[0].length ?? 0;
  const spaces = match?.[1]?.length ?? 0;

  return spaces === 0 || spaces === 5 ? marker - spaces + 1 : marker;
}

/* columns are 1-based content starts */
export function containerOf(path: readonly MdastNode[], source: string): ContainerMark[] {
  const marks: ContainerMark[] = [];
  let column = 1;

  for (const node of path) {
    const start = node.position?.start;
    const offset = start?.offset;

    if (start === undefined || offset === undefined) {
      continue;
    }

    if (node.type === "blockquote") {
      const quote = source.indexOf(">", offset);
      const spaced = source.charAt(quote + 1) === " " ? 1 : 0;

      marks.push({ kind: "quote" });
      column = start.column + (quote - offset) + 1 + spaced;
    } else if (node.type === "listItem") {
      const content = start.column + itemWidth(source, offset);

      marks.push({ kind: "indent", width: Math.max(0, content - column) });
      column = content;
    }
  }

  return marks;
}

export function containerPrefix(marks: readonly ContainerMark[]): string {
  return marks.map((mark) => (mark.kind === "quote" ? "> " : " ".repeat(mark.width))).join("");
}

/* null when the line has left the container */
export function withoutContainer(line: string, marks: readonly ContainerMark[]): string | null {
  let rest = line;

  for (const mark of marks) {
    if (mark.kind === "quote") {
      const marker = QUOTE_MARKER.exec(rest)?.[0];

      if (marker === undefined) {
        return null;
      }

      rest = rest.slice(marker.length);
      rest = rest.startsWith(" ") ? rest.slice(1) : rest;
    } else if (rest.startsWith(" ".repeat(mark.width))) {
      rest = rest.slice(mark.width);
    } else {
      return null;
    }
  }

  return rest;
}

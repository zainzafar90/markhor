import { parseRoot, type MdastNode } from "./markdown-parse-context.ts";

/* an unclosed block must not make the scan quadratic */
const SCAN_WINDOW = 2_000;

const OPENER = "<details(?:[ \\t]+open)?[ \\t]*>";

const HEAD = new RegExp(`^${OPENER}\\s*(?:<summary>([\\s\\S]*?)</summary>)?\\s*$`, "i");

const WHOLE = new RegExp(
  `^${OPENER}\\s*(?:<summary>([\\s\\S]*?)</summary>)?([\\s\\S]*?)</details>\\s*$`,
  "i",
);

const OPEN_START = new RegExp(`^${OPENER}`, "i");

const CLOSE_ONLY = /^<\/details>\s*$/i;

export type DetailsMatch = {
  /* Markdown source of the summary; "" when absent */
  summary: string;
  inner: MdastNode[];
  /* index of the first node after the block */
  next: number;
};

function wholeNode(value: string): DetailsMatch | null {
  const match = WHOLE.exec(value.trim());
  const body = match?.[2];

  if (match === null || body === undefined || /<details/i.test(body)) {
    return null;
  }

  return { summary: match[1]?.trim() ?? "", inner: parseRoot(body).children, next: 0 };
}

type Closer = { found: false } | { found: true; rest: MdastNode | null };

/* a paragraph that ends with the closing tag */
function closerIn(node: MdastNode): Closer {
  const last = node.type === "paragraph" ? node.children.at(-1) : undefined;

  if (node.type !== "paragraph" || last?.type !== "html") {
    return { found: false };
  }

  if (last.value.trim().toLowerCase() !== "</details>") {
    return { found: false };
  }

  const kept = node.children.slice(0, -1);
  const tail = kept.at(-1);

  if (tail?.type === "text") {
    kept.splice(-1, 1, { ...tail, value: tail.value.trimEnd() });
  }

  const empty = kept.every((child) => child.type === "text" && child.value === "");

  return { found: true, rest: empty ? null : { ...node, children: kept } };
}

function scanForCloser(
  nodes: readonly MdastNode[],
  index: number,
  summary: string,
): DetailsMatch | null {
  const end = Math.min(nodes.length, index + 1 + SCAN_WINDOW);
  let depth = 1;

  for (let at = index + 1; at < end; at += 1) {
    const node = nodes[at];

    if (node?.type === "html") {
      const value = node.value.trim();

      if (CLOSE_ONLY.test(value)) {
        depth -= 1;
      } else if (OPEN_START.test(value) && !WHOLE.test(value)) {
        depth += 1;
      }

      if (depth === 0) {
        return { summary, inner: nodes.slice(index + 1, at), next: at + 1 };
      }

      continue;
    }

    const closer = node !== undefined && depth === 1 ? closerIn(node) : { found: false as const };

    if (closer.found) {
      const inner = [...nodes.slice(index + 1, at), ...(closer.rest === null ? [] : [closer.rest])];

      return { summary, inner, next: at + 1 };
    }
  }

  return null;
}

/* exact <details> blocks only: no attributes but open */
export function detailsAt(nodes: readonly MdastNode[], index: number): DetailsMatch | null {
  const node = nodes[index];

  if (node?.type !== "html" || !OPEN_START.test(node.value.trim())) {
    return null;
  }

  const whole = wholeNode(node.value);

  if (whole !== null) {
    return { ...whole, next: index + 1 };
  }

  const head = HEAD.exec(node.value.trim());

  return head === null ? null : scanForCloser(nodes, index, head[1]?.trim() ?? "");
}

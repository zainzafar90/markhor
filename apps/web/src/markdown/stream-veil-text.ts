export type FlatText = { text: string; nodes: Text[]; starts: number[] };

/* chrome text (line counts, Copy) changes mid-stream */
const CHROME = "figcaption, button";

function skipChrome(node: Node): number {
  if (node instanceof Element) {
    return node.matches(CHROME) ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_SKIP;
  }

  return NodeFilter.FILTER_ACCEPT;
}

/* the reading text of an element, as one string */
export function flatText(root: Element): FlatText {
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT, {
    acceptNode: skipChrome,
  });
  const nodes: Text[] = [];
  const starts: number[] = [];
  const parts: string[] = [];
  let length = 0;

  for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
    if (node instanceof Text) {
      nodes.push(node);
      starts.push(length);
      parts.push(node.data);
      length += node.data.length;
    }
  }

  return { text: parts.join(""), nodes, starts };
}

function pointAt(flat: FlatText, offset: number): [Text, number] | null {
  for (let index = flat.nodes.length - 1; index >= 0; index -= 1) {
    const node = flat.nodes[index];
    const start = flat.starts[index];

    if (node !== undefined && start !== undefined && start <= offset) {
      return [node, Math.min(offset - start, node.data.length)];
    }
  }

  return null;
}

export function rangeOf(flat: FlatText, start: number, end: number): Range | null {
  const from = pointAt(flat, start);
  const to = pointAt(flat, end);

  if (from === null || to === null) {
    return null;
  }

  const range = document.createRange();

  range.setStart(from[0], from[1]);
  range.setEnd(to[0], to[1]);
  return range;
}

import {
  emptyIndex,
  pointAt,
  spliceTail,
  stableCount,
  type IndexChange,
  type TextIndex,
} from "./stream-veil-index.ts";

/* chrome text (line counts, Copy) changes mid-stream */
const CHROME = "figcaption, button";

function skipChrome(node: Node): number {
  if (node instanceof Element) {
    return node.matches(CHROME) ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_SKIP;
  }

  return NodeFilter.FILTER_ACCEPT;
}

function* textAfter(root: Element, last: Text | undefined): Generator<Text> {
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT, {
    acceptNode: skipChrome,
  });

  if (last !== undefined) {
    walker.currentNode = last;
  }

  for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
    if (node instanceof Text) {
      yield node;
    }
  }
}

/* the reading text of an element, by node */
export function indexText(root: Element): TextIndex<Text> {
  const index = emptyIndex<Text>();

  spliceTail(index, 0, textAfter(root, undefined));
  return index;
}

function inChrome(record: MutationRecord): boolean {
  const target = record.target instanceof Element ? record.target : record.target.parentElement;

  return target?.closest(CHROME) != null;
}

function precedes(reference: Node, node: Node): boolean {
  const position = reference.compareDocumentPosition(node);

  return (
    (position & Node.DOCUMENT_POSITION_PRECEDING) !== 0 &&
    (position & Node.DOCUMENT_POSITION_DISCONNECTED) === 0
  );
}

/* text strictly before where this record changed */
function before(node: Text, record: MutationRecord): boolean {
  if (record.type === "characterData") {
    return node !== record.target && precedes(record.target, node);
  }

  const previous = record.previousSibling;

  if (previous === null) {
    return precedes(record.target, node) && !record.target.contains(node);
  }

  return previous.isConnected && (previous.contains(node) || precedes(previous, node));
}

/* rereads from the first touched node */
export function reindexText(
  index: TextIndex<Text>,
  root: Element,
  records: readonly MutationRecord[],
): IndexChange | null {
  const relevant = records.filter((record) => !inChrome(record));

  if (relevant.length === 0) {
    return null;
  }

  const keep = stableCount(
    index.nodes,
    (node) => root.contains(node) && relevant.every((record) => before(node, record)),
  );

  return spliceTail(index, keep, textAfter(root, index.nodes[keep - 1]));
}

export function rangeOf(index: TextIndex<Text>, start: number, end: number): Range | null {
  const from = pointAt(index, start);
  const to = pointAt(index, end);

  if (from === null || to === null) {
    return null;
  }

  const range = document.createRange();

  range.setStart(from[0], from[1]);
  range.setEnd(to[0], to[1]);
  return range;
}

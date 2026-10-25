/* reading text as nodes with their offsets */
export type TextIndex<N> = { nodes: N[]; starts: number[]; parts: string[]; length: number };

export type IndexChange = { from: number; before: string; after: string };

export function emptyIndex<N>(): TextIndex<N> {
  return { nodes: [], starts: [], parts: [], length: 0 };
}

/* scans back from the end; streams change the tail */
export function stableCount<N>(nodes: readonly N[], isStable: (node: N) => boolean): number {
  let count = nodes.length;

  while (count > 0) {
    const node = nodes[count - 1];

    if (node !== undefined && isStable(node)) {
      break;
    }

    count -= 1;
  }

  return count;
}

/* swaps nodes from `keep` on for a fresh tail */
export function spliceTail<N extends { data: string }>(
  index: TextIndex<N>,
  keep: number,
  tail: Iterable<N>,
): IndexChange {
  const from =
    keep === 0 ? 0 : (index.starts[keep - 1] ?? 0) + (index.parts[keep - 1]?.length ?? 0);
  const before = index.parts.slice(keep).join("");
  let length = from;

  index.nodes.length = keep;
  index.starts.length = keep;
  index.parts.length = keep;

  for (const node of tail) {
    index.nodes.push(node);
    index.starts.push(length);
    index.parts.push(node.data);
    length += node.data.length;
  }

  index.length = length;
  return { from, before, after: index.parts.slice(keep).join("") };
}

/* last node starting at or before `offset` */
export function pointAt<N>(index: TextIndex<N>, offset: number): [N, number] | null {
  let low = 0;
  let high = index.nodes.length - 1;
  let found = -1;

  while (low <= high) {
    const middle = (low + high) >> 1;

    if ((index.starts[middle] ?? 0) <= offset) {
      found = middle;
      low = middle + 1;
    } else {
      high = middle - 1;
    }
  }

  const node = index.nodes[found];

  if (node === undefined) {
    return null;
  }

  const start = index.starts[found] ?? 0;

  return [node, Math.min(offset - start, index.parts[found]?.length ?? 0)];
}
